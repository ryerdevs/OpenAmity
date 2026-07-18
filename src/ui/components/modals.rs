use dioxus::prelude::*;

#[component]
pub fn CreateServerModal(on_close: EventHandler<()>) -> Element {
    let mut server_name = use_signal(|| String::new());

    rsx! {
        div { class: "fixed inset-0 z-50 flex items-center justify-center bg-black/70 animate-fade-in",
            // Click outside to close
            div { class: "absolute inset-0 cursor-pointer", onclick: move |_| on_close.call(()) }

            div { class: "relative bg-[#313338] rounded-xl w-[440px] shadow-2xl overflow-hidden flex flex-col transform transition-transform animate-scale-up",
                div { class: "p-6 text-center",
                    h2 { class: "text-2xl font-bold text-[#F2F3F5] mb-2", "Personaliza tu servidor" }
                    p { class: "text-[#B5BAC1] text-sm px-4", "Ponle un nombre a tu nuevo servidor y añade un icono. Siempre podrás cambiarlo más tarde." }

                    div { class: "flex justify-center mt-6 mb-4",
                        div { class: "relative group cursor-pointer",
                            div { class: "w-20 h-20 rounded-full bg-[#1E1F22] border border-dashed border-[#5865F2]/50 flex items-center justify-center overflow-hidden transition-colors group-hover:border-[#5865F2] group-hover:bg-[#2B2D31]",
                                svg { class: "w-8 h-8 text-[#5865F2]", fill: "none", view_box: "0 0 24 24", stroke: "currentColor", stroke_width: "2",
                                    path { stroke_linecap: "round", stroke_linejoin: "round", d: "M3 9a2 2 0 012-2h.93a2 2 0 001.664-.89l.812-1.22A2 2 0 0110.07 4h3.86a2 2 0 011.664.89l.812 1.22A2 2 0 0018.07 7H19a2 2 0 012 2v9a2 2 0 01-2 2H5a2 2 0 01-2-2V9z" }
                                    path { stroke_linecap: "round", stroke_linejoin: "round", d: "M15 13a3 3 0 11-6 0 3 3 0 016 0z" }
                                }
                            }
                            div { class: "absolute top-0 right-0 bg-[#5865F2] rounded-full p-1 border-2 border-[#313338]",
                                svg { class: "w-3 h-3 text-white", fill: "none", view_box: "0 0 24 24", stroke: "currentColor", stroke_width: "3",
                                    path { stroke_linecap: "round", stroke_linejoin: "round", d: "M12 4v16m8-8H4" }
                                }
                            }
                        }
                    }

                    div { class: "text-left mt-4",
                        label { class: "block text-xs font-bold text-[#B5BAC1] uppercase tracking-wide mb-2", "Nombre del Servidor *" }
                        input {
                            type: "text",
                            class: "w-full bg-[#1E1F22] text-[#F2F3F5] px-3 py-2.5 rounded text-sm outline-none focus:ring-2 focus:ring-[#5865F2] transition-all",
                            placeholder: "El servidor de CyberPunk99",
                            value: "{server_name}",
                            oninput: move |evt| server_name.set(evt.value().clone())
                        }
                    }
                }

                div { class: "bg-[#2B2D31] p-4 flex justify-between items-center",
                    button { class: "text-[#F2F3F5] text-sm hover:underline font-medium px-4 py-2",
                        onclick: move |_| on_close.call(()),
                        "Atrás"
                    }
                    button { class: "bg-[#5865F2] hover:bg-[#4752C4] text-white px-6 py-2.5 rounded font-medium text-sm transition-colors disabled:opacity-50",
                        disabled: server_name().trim().is_empty(),
                        onclick: move |_| {
                            // TODO: Create server logic
                            on_close.call(());
                        },
                        "Crear"
                    }
                }
            }
        }
    }
}

#[component]
pub fn UserSettingsModal(on_close: EventHandler<()>) -> Element {
    rsx! {
        div { class: "fixed inset-0 z-50 flex bg-[#313338] animate-fade-in",
            // Sidebar Settings
            div { class: "w-1/3 min-w-[250px] max-w-[300px] bg-[#2B2D31] h-full flex flex-col items-end py-14 px-4 overflow-y-auto",
                div { class: "w-48 flex flex-col gap-1",
                    h3 { class: "text-xs font-bold text-[#949BA4] uppercase tracking-wider mb-2 px-2", "Ajustes de Usuario" }

                    div { class: "px-2 py-1.5 bg-[#404249] text-[#F2F3F5] rounded font-medium cursor-pointer mb-1", "Mi Cuenta" }
                    div { class: "px-2 py-1.5 text-[#B5BAC1] hover:bg-[#35373C] hover:text-[#DBDEE1] rounded font-medium cursor-pointer mb-1", "Perfiles" }
                    div { class: "px-2 py-1.5 text-[#B5BAC1] hover:bg-[#35373C] hover:text-[#DBDEE1] rounded font-medium cursor-pointer mb-1", "Privacidad y Seguridad" }

                    div { class: "w-full h-px bg-[#3F4147] my-3" }

                    h3 { class: "text-xs font-bold text-[#949BA4] uppercase tracking-wider mb-2 px-2", "Ajustes de Aplicación" }
                    div { class: "px-2 py-1.5 text-[#B5BAC1] hover:bg-[#35373C] hover:text-[#DBDEE1] rounded font-medium cursor-pointer mb-1", "Voz y Video" }
                    div { class: "px-2 py-1.5 text-[#B5BAC1] hover:bg-[#35373C] hover:text-[#DBDEE1] rounded font-medium cursor-pointer mb-1", "Apariencia" }

                    div { class: "w-full h-px bg-[#3F4147] my-3" }

                    div { class: "px-2 py-1.5 text-[#F23F43] hover:bg-[#F23F43]/10 rounded font-medium cursor-pointer", "Cerrar Sesión" }
                }
            }

            // Content
            div { class: "flex-1 h-full py-14 px-10 overflow-y-auto relative",
                div { class: "max-w-[740px]",
                    h2 { class: "text-xl font-bold text-[#F2F3F5] mb-6", "Mi Cuenta" }

                    div { class: "bg-[#1E1F22] rounded-xl overflow-hidden mb-6",
                        div { class: "h-24 bg-[#5865F2] w-full relative" }
                        div { class: "px-4 pb-4 relative",
                            div { class: "flex justify-between items-start",
                                div { class: "w-20 h-20 rounded-full bg-[#1E1F22] p-1.5 -mt-10 relative",
                                    div { class: "w-full h-full rounded-full bg-[#5865F2] flex items-center justify-center text-white font-bold text-2xl border-2 border-transparent",
                                        "C"
                                    }
                                }
                                button { class: "mt-4 bg-[#5865F2] hover:bg-[#4752C4] text-white px-4 py-1.5 rounded text-sm font-medium transition-colors",
                                    "Editar Perfil de Usuario"
                                }
                            }

                            div { class: "mt-4 bg-[#2B2D31] rounded-lg p-4 flex flex-col gap-4",
                                div { class: "flex justify-between items-center",
                                    div {
                                        div { class: "text-xs font-bold text-[#B5BAC1] uppercase", "Nombre a Mostrar" }
                                        div { class: "text-[#F2F3F5] text-base", "CyberPunk99" }
                                    }
                                    button { class: "bg-[#4E5058] hover:bg-[#6D6F78] text-white px-4 py-1.5 rounded text-sm font-medium transition-colors", "Editar" }
                                }
                                div { class: "flex justify-between items-center",
                                    div {
                                        div { class: "text-xs font-bold text-[#B5BAC1] uppercase", "Nombre de Usuario" }
                                        div { class: "text-[#F2F3F5] text-base", "cyberpunk_oficial" }
                                    }
                                    button { class: "bg-[#4E5058] hover:bg-[#6D6F78] text-white px-4 py-1.5 rounded text-sm font-medium transition-colors", "Editar" }
                                }
                            }
                        }
                    }

                    h3 { class: "text-xs font-bold text-[#B5BAC1] uppercase tracking-wider mb-2", "Autenticación Local" }
                    div { class: "bg-[#2B2D31] p-4 rounded-lg flex justify-between items-center",
                        div {
                            div { class: "text-[#F2F3F5] font-medium mb-1", "Contraseña Local" }
                            div { class: "text-sm text-[#949BA4]", "Tu contraseña cifra tu semilla localmente." }
                        }
                        button { class: "bg-[#4E5058] hover:bg-[#6D6F78] text-white px-4 py-2 rounded text-sm font-medium transition-colors", "Cambiar Contraseña" }
                    }
                }

                // Close button
                div { class: "absolute top-14 right-10 flex flex-col items-center gap-2 cursor-pointer group",
                    onclick: move |_| on_close.call(()),
                    div { class: "w-9 h-9 rounded-full border-2 border-[#B5BAC1] flex items-center justify-center group-hover:bg-[#35373C] transition-colors",
                        svg { class: "w-5 h-5 text-[#B5BAC1]", fill: "none", stroke: "currentColor", view_box: "0 0 24 24", stroke_width: "2",
                            path { stroke_linecap: "round", stroke_linejoin: "round", d: "M6 18L18 6M6 6l12 12" }
                        }
                    }
                    span { class: "text-xs font-bold text-[#B5BAC1] uppercase", "Esc" }
                }
            }
        }
    }
}
