//! Stubs estruturais para integração nativa com Windows 11.
//! Implementações reais serão adicionadas progressivamente nos Marcos 2 e 3.

pub fn target_platform_label() -> &'static str {
    if cfg!(target_os = "windows") {
        "Windows 11"
    } else if cfg!(target_os = "linux") {
        "Linux (suporte futuro)"
    } else {
        "Sistema operacional não suportado"
    }
}
