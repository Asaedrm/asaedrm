## Qué hace ReLU en una red neuronal

Imagina que una capa de una red neuronal produce `[-2, 0, 1.5, -0.25]`. Una función de activación llamada [ReLU](https://docs.pytorch.org/docs/stable/generated/torch.nn.ReLU.html) cambia los valores negativos por cero y deja el resto como está. Cada posición se puede calcular por separado. Eso nos permite repartir el trabajo entre hilos de la GPU.

El proyecto [Rust-CUDA](https://github.com/Rust-GPU/rust-cuda) permite escribir en Rust las funciones que ejecuta la GPU. En este ejercicio usaremos [cudarc](https://docs.rs/cudarc/0.19.10/cudarc/) para controlar la GPU desde Rust y escribiremos una de esas funciones, llamada *kernel*, en CUDA C++.

## Primero comprueba el resultado en CPU

Con [Rust y Cargo](https://rustup.rs/) instalados, crea un proyecto. Esta parte también funciona en una laptop sin tarjeta NVIDIA.

```sh
cargo new relu
cd relu
```

Agrega esta sección al final de `Cargo.toml`. La opción `optional` permite compilar el programa de CPU sin tener CUDA instalado.

```toml
[dependencies.cudarc]
version = "=0.19.10"
optional = true
features = [
    "cuda-version-from-build-system"
]
```

Reemplaza `src/main.rs` por el siguiente código. Cargo solo incluirá el bloque que llama a `gpu` cuando actives la opción `cudarc`.

```rust
use std::error::Error;

type Fallo = Box<dyn Error>;

fn main() -> Result<(), Fallo> {
    let x = [
        -2.0_f32, 0.0, 1.5, -0.25
    ];
    let cpu = x.map(|v| v.max(0.0));
    println!("CPU {cpu:?}");

    #[cfg(feature = "cudarc")]
    {
        let y = gpu(&x)?;
        assert_eq!(y, cpu);
        println!("GPU {y:?}");
    }
    Ok(())
}
```

Ejecuta `cargo run`. Debes ver `CPU [0.0, 0.0, 1.5, 0.0]`. Si solo tienes CPU, puedes probar otros valores con este mismo comando.

## Asigna una posición a cada hilo

Para continuar necesitas Linux o Windows con una GPU NVIDIA compatible, su controlador y una versión del kit de desarrollo que admita cudarc, por ejemplo [CUDA Toolkit 12.8](https://developer.nvidia.com/cuda-12-8-1-download-archive). Comprueba que `nvidia-smi` muestre la tarjeta y que `nvcc --version` devuelva la versión del kit. Cargo usa este último comando para elegir las interfaces de CUDA al compilar.

Crea `src/relu.cu` con esta función.

```cpp
extern "C" __global__
void relu(float* x, unsigned int n) {
    unsigned int i =
        blockIdx.x * blockDim.x
        + threadIdx.x;
    if (i < n && x[i] < 0.0f) {
        x[i] = 0.0f;
    }
}
```

CUDA agrupa los hilos en [bloques](https://docs.nvidia.com/cuda/cuda-programming-guide/02-basics/writing-cuda-kernels.html). Si cada bloque tuviera 32 hilos, el hilo 2 del bloque 1 tendría el índice 34. Para nuestra entrada de cuatro valores ese hilo sobra. Por eso comprobamos `i < n` antes de leer `x[i]`.

## Lanza el kernel desde Rust

Añade esta función al final de `src/main.rs`. La biblioteca [NVRTC](https://docs.nvidia.com/cuda/nvrtc/index.html) compila el código de `relu.cu` cuando se ejecuta el programa. Rust copia los datos a la tarjeta, lanza la función y recupera el resultado.

```rust
#[cfg(feature = "cudarc")]
fn gpu(
    x: &[f32],
) -> Result<Vec<f32>, Fallo> {
    use cudarc::driver::{
        CudaContext, LaunchConfig,
        PushKernelArg,
    };
    use cudarc::nvrtc::compile_ptx;

    let ctx = CudaContext::new(0)?;
    let cola = ctx.default_stream();
    let fuente =
        include_str!("relu.cu");
    let ptx = compile_ptx(fuente)?;
    let modulo =
        ctx.load_module(ptx)?;
    let f =
        modulo.load_function("relu")?;

    let n = u32::try_from(x.len())?;
    let mut datos =
        cola.clone_htod(x)?;
    let cfg =
        LaunchConfig::for_num_elems(n);
    let mut args =
        cola.launch_builder(&f);
    args.arg(&mut datos).arg(&n);
    unsafe { args.launch(cfg)? };
    Ok(cola.clone_dtoh(&datos)?)
}
```

El bloque `unsafe` señala una comprobación que nos toca hacer. El kernel espera primero un puntero a valores `float` y después un entero sin signo de 32 bits. Pasamos un búfer de `f32` y su longitud como `u32`, en ese orden. Cada hilo que escribe modifica una posición distinta dentro del búfer.

```sh
cargo run --features cudarc
```

Si ves las dos líneas, `assert_eq!` comprobó que CPU y GPU coinciden. Para probar el límite entre bloques, sustituye la entrada por `let x = [-1.0_f32; 1025];` y quita los dos `println!`. Con esta versión de cudarc, el primer bloque procesa 1024 valores y solo un hilo del segundo debe escribir.

Con cuatro números, el tiempo de compilar el kernel y copiar los datos puede dominar la prueba. Si quieres medir el beneficio de usar la GPU, reutiliza el módulo cargado, procesa varios lotes y separa el tiempo de transferencia del tiempo de cálculo. Espera a que termine la cola con `cola.synchronize()?` antes de detener el cronómetro.
