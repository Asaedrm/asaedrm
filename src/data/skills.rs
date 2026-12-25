#[derive(Clone)]
pub struct Project {
    pub name: String,
    pub description: String,
}

#[derive(Clone)]
pub struct SkillData {
    pub id: String,
    pub name: String,
    pub icon: String,
    pub color: String,
    pub description: String,
    pub projects: Vec<Project>,
}

pub fn get_skill_details(name: &str) -> SkillData {
    match name {
        "React" => SkillData {
            id: "modal_react".to_string(),
            name: "React".to_string(),
            icon: "devicon-react-original".to_string(),
            color: "#07566a".to_string(),
            description: "Especialista en arquitecturas Microfrontend y creación de librerías de componentes core para branding unificado.".to_string(),
            projects: vec![
                Project { name: "Core UI Library".to_string(), description: "Sistema de diseño distribuido vía Module Federation.".to_string() },
            ],
        },
        "Next.js" => SkillData {
            id: "modal_next".to_string(),
            name: "Next.js".to_string(),
            icon: "devicon-nextjs-plain".to_string(),
            color: "#202c2a".to_string(),
            description: "Implementación de SSR y optimización de Web Vitals para productos financieros de alto tráfico.".to_string(),
            projects: vec![
                Project { name: "Portal Público Kubo".to_string(), description: "Migración de servicios legacy a Next.js.".to_string() },
                Project { name: "Ventu".to_string(), description: "Tienda web y panel de administración en Next.js.".to_string() },
            ],
        },
        "TS" => SkillData {
            id: "modal_ts".to_string(),
            name: "TypeScript".to_string(),
            icon: "devicon-typescript-plain".to_string(),
            color: "#174f91".to_string(),
            description: "Desarrollo basado en tipos estrictos para garantizar la robustez y mantenibilidad de aplicaciones a gran escala.".to_string(),
            projects: vec![
                Project { name: "Ventu".to_string(), description: "Cliente de comercio compartido entre Next.js y Expo.".to_string() },
                Project { name: "Medora".to_string(), description: "Agenda de citas para clínicas y consultorios en Angular.".to_string() },
                Project { name: "Point".to_string(), description: "Punto de venta en Angular con una interfaz compartida entre la web y la aplicación de escritorio.".to_string() },
            ],
        },
        "Tailwind" => SkillData {
            id: "modal_tail".to_string(),
            name: "Tailwind CSS".to_string(),
            icon: "devicon-tailwindcss-original".to_string(),
            color: "#086775".to_string(),
            description: "Diseño de sistemas visuales modernos, minimalistas y altamente performantes mediante utility-first CSS.".to_string(),
            projects: vec![],
        },
        "Leptos" => SkillData {
            id: "modal_rust".to_string(),
            name: "Rust / Leptos".to_string(),
            icon: "devicon-rust-original".to_string(),
            color: "#91351e".to_string(),
            description: "Uso Rust para construir servicios HTTP con Axum e interfaces web con Leptos y WebAssembly.".to_string(),
            projects: vec![
                Project { name: "Forge Core".to_string(), description: "Bibliotecas de Rust para las API de Medora y Ventu. La versión 0.9 limita el acceso a las métricas y oculta los datos del proveedor en los errores de correo.".to_string() },
                Project { name: "Este portafolio".to_string(), description: "Desarrollado con Leptos (CSR) y Rust.".to_string() },
                Project { name: "Point".to_string(), description: "La caja de escritorio usa Tauri y Rust para recibir por la red local los códigos que escanea el celular.".to_string() },
            ],
        },
        "NestJS" => SkillData {
            id: "modal_nest".to_string(),
            name: "NestJS".to_string(),
            icon: "devicon-nestjs-original".to_string(),
            color: "#a11645".to_string(),
            description: "Arquitectura de microservicios y APIs REST escalables con enfoque en seguridad y gestión de datos.".to_string(),
            projects: vec![
                Project { name: "S3 API Manager".to_string(), description: "Backend para gestión de archivos en AWS S3.".to_string() },
            ],
        },
        "AWS" => SkillData {
            id: "modal_aws".to_string(),
            name: "AWS".to_string(),
            icon: "devicon-amazonwebservices-plain-wordmark".to_string(),
            color: "#794700".to_string(),
            description: "Gestión de infraestructura cloud, almacenamiento S3 y automatización de despliegues con CI/CD en AWS Amplify.".to_string(),
            projects: vec![],
        },
        "Git" => SkillData {
            id: "modal_git".to_string(),
            name: "Git".to_string(),
            icon: "devicon-git-plain".to_string(),
            color: "#96351e".to_string(),
            description: "Control de versiones avanzado y flujos de trabajo colaborativos en entornos profesionales.".to_string(),
            projects: vec![],
        },
        _ => SkillData {
            id: format!("modal_{}", name.to_lowercase().replace('.', "_")),
            name: name.to_string(),
            icon: "devicon-code-plain".to_string(), // Icono genérico de código en lugar de Rust
            color: "#888888".to_string(),
            description: "Dominando esta tecnología para crear soluciones innovadoras.".to_string(),
            projects: vec![],
        },
    }
}
