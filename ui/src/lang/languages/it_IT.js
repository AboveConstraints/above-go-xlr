/*  Italian (Italy) language
 */


export default {
    message: {
        // Above: shared labels
        common: {
            simple: "Semplice",
            advanced: "Avanzato",
        },

        // For these, the keys map directly to their GoXLR Channel Names
        channels: {
            All: "Tutti",
            Mic: "Mic",
            Chat: "Chat Vocale",
            Music: "Musica",
            Game: "Gioco",
            Console: "Console",
            LineIn: "Line In",
            System: "Sistema",
            Sample: "Campioni",
            LineOut: "Line Out",
            Headphones: "Cuffie",
            MicMonitor: "Monitor Mic",
            StreamMix: "Mix Diretta",
            ChatMic: "Mic Chat",
            Sampler: "Campionatore",
            VOD: "VOD",
        },

        faders: {
            A: "Canale 1",
            B: "Canale 2",
            C: "Canale 3",
            D: "Canale 4"
        },

        suffixes: {
            decibels: "dB",
            percentage: "%",
            milliseconds: "ms",
            hertz: "Hz",
            kilohertz: "KHz",
            ratio: ":{value}",
            beatsPerMinute: "BPM",
        },

        modalButtons: {
            ok: "Ok",
            yes: "Sì",
            no: "No",
            cancel: "Annulla"
        },

        // These Strings appear in the tabs throughout the pages
        navigation: {
            // Tabs at the top of the Page
            profiles: "Profili",
            presets: "Preset",
            samples: "Campioni",

            // Main Navigation Tabs
            microphone: "Mic",
            mixer: "Mixer",
            configuration: "Configurazione",
            effects: "Effetti",
            sampler: "Campionatore",
            lighting: "Illuminazione",
            routing: "Routing",
            system: "Sistema",

            // Navigation Sections on the Lighting Page
            lightingGlobal: "Globale",
            lightingMixer: "Mixer",
            lightingEffects: "Effetti",
            lightingSampler: "Campionatore",
            lightingCough: "Tosse",

            // Accessibility Messages (these are announced to screen readers)
            accessibilityProfileSection: "Profili e File",
            accessibilityDeviceSection: "Impostazioni Dispositivo",
            accessibilityLightingSection: "Impostazioni Illuminazione",
        },

        // Strings that appear in the Mic tab, note that the Profile Strings are handled in 'profileManager'
        microphone: {
            profiles: {
                title: "Profili Mic"
            },

            setup: {
                button: "Configurazione Mic",
                title: "Configurazione Mic",
                type: "Tipo Mic",
                gain: "Guadagno",

                // Microphone Types
                xlr: "Microfono XLR",
                phantom: "XLR + Phantom (+{voltage}V)",
                jack: "3.5mm",
            },
            waveform: {
                loud: "Troppo Forte",
                good: "Giusto",
                gate_estimated: "Il Gate è una stima",
                preview: "Anteprima voce"
            },

            gate: {
                title: "Gate",
                threshold: "Soglia",
                attenuation: "Attenuazione",
                attack: "Attacco",
                release: "Rilascio",
            },

            equaliser: {
                title: "Equalizzatore",
                reset: "Reset",
                enableFineTune: "Abilita controllo di precisione",
                bass: "Bassi",
                mid: "Medi",
                treble: "Alti",
            },

            compressor: {
                title: "Compressore",
                amount: "Quantità",
                threshold: "Soglia",
                ratio: "Rapporto",
                attack: "Attacco",
                release: "Rilascio",
                makeUpGain: "Guadagno aggiuntivo",
            },

            extras: {
                title: "Extra",
                deEsser: "De-Esser",
                bleep: "Bip",
            }
        },

        mixer: {
            strip: {
                open: "Configura questo fader",
                mute: "Silenzia",
                unmute: "Riattiva",
            },
            // Box Headers
            inputs: "Ingressi",
            outputs: "Uscite",
            mixAssignment: "Assegnamento Mix",

            // Submix Checkbox
            submix: "Submix",

            // Mix Assignment
            channelA: "A",
            channelB: "B"
        },

        // Strings in the Configuration Tab
        configuration: {
            // This is common between Faders and Cough Buttons
            mute_behaviour: {
                base: "Muta verso {channel}",
                all: "Muta verso @:message.channels.All",
                stream: "Muta verso @:message.channels.StreamMix",
                chatMic: "Muta verso @:message.channels.ChatMic",
                headphones: "Muta verso @:message.channels.Headphones",
                lineOut: "Muta verso @:message.channels.LineOut",
            },
            muteBehaviourTitle: "Comportamento Muto",
            muteBehaviourLabel: "Comportamento Muto per {channel}",

            // Config for the Faders
            faders: {
                title: "Fader",
                channelTitle: "Canale",
                sourceTitle: "Fonte",
                sourceLabel: "Fonte per {channel}",
            },

            // Configuration for the Cough Button
            cough: {
                behaviour: {
                    hold: "Tieni Premuto",
                    toggle: "Premi",
                },

                title: "Impostazioni Tasto Tosse",
                behaviourTitle: "Comportamento Tasto Tosse",
            }
        },

        effects: {
            preset: {
                title: "Preset",
                group: "Gruppo",

                menuLoad: "Carica",
                menuRename: "Rinomina",
                menuSave: "Salva nella Libreria",


                loadPreset: "Carica Preset",

                renamePresetTitle: "Rinomina Preset",
                renamePresetPlaceholder: "Nome Nuovo Preset",
                renamePresetOk: "@:message.modalButtons.ok",
                renamePresetCancel: "@:message.modalButtons.cancel",

                noPresets: "Al momento non sono presenti preset nella libreria, salva o copiane qualcuno per farli apparire qui.",
                loadPresetOk: "@:message.modalButtons.ok",

                confirmTitle: "Conferma Caricamento Preset",
                confirmMessage: "Caricare questo preset sostituirà qualsiasi modifica non salvata su questa banca effetti, vuoi procedere?",
                confirmOk: "@:message.modalButtons.ok",
                confirmCancel: "@:message.modalButtons.cancel",

                overwriteTitle: "Conferma Sovrascrizione Preset",
                overwriteMessage: "Il preset {current} esiste già nella tua libreria, vuoi sovrascriverlo?",
                overwriteConfirm: "Sovrascrivi",
                overwriteCancel: "@:message.modalButtons.cancel",

                accessibilityOpenPresetDirectory: "Apri Cartella Preset",
                accessibilityPresetLoaded: "Preset {name} caricato su {bank}",
                accessibilityPresetSaved: "Preset {name} salvato nella Libreria",
            },
            reverb: {
                title: "Riverbero",
                style: "Stile",

                styles: {
                    library: "Libreria",
                    darkBloom: "Dark Bloom",
                    musicClub: "Discoteca",
                    realPlate: "Real Plate",
                    chapel: "Cappella",
                    hockeyArena: "Arena Hockey"
                },

                amount: "Quantità",
                decay: "Decadimento",
                earlyLevel: "Livello di Inizio",
                tailLevel: "Livello di Coda",
                preDelay: "Pre-ritardo",
                lowColour: "Colore Basso",
                highColour: "Colore Alto",
                highFactor: "Fattore Alto",
                diffuse: "Diffusione",
                modSpeed: "Velocità Mod",
                modDepth: "Profondità Mod"
            },

            echo: {
                title: "Eco",

                style: "Stile",
                styles: {
                    quarter: "Quarto",
                    eighth: "Ottavo",
                    triplet: "Terzina",
                    pingPong: "Ping Pong",
                    classicSlap: "Schiaffo Classico",
                    multiTap: "Tocco Multiplo"
                },

                amount: "Quantità",
                feedback: "Ritorno",
                tempo: "Ritmo",
                delayLeft: "Ritardo Sx",
                delayRight: "Ritardo Dx",
                feedbackLeft: "Ritorno Sx",
                feedbackRight: "Ritorno Dx",
                xfbLeftToRight: "XFB Sx a Dx",
                xfbRightToLeft: "XFB Dx a Sx",
            },

            pitch: {
                title: "Tono",

                style: "Stile",
                styles: {
                    narrow: "Stretto",
                    wide: "Largo"
                },

                amount: "Quantità",
                character: "Carattere"
            },

            gender: {
                title: "Genere",

                style: "Stile",
                styles: {
                    narrow: "Stretto",
                    medium: "Medio",
                    wide: "Largo"
                },

                amount: "Quantità"
            },

            megaphone: {
                title: "Megafono",

                style: "Stile",
                styles: {
                    megaphone: "Megafono",
                    radio: "Radio",
                    onThePhone: "Al Telefono",
                    overdrive: "Sovraccarico",
                    buzzCutt: "Capelli a Spazzola",
                    tweed: "Tweed"
                },

                amount: "Quantità",
                postGain: "Guadagno Aggiuntivo"
            },

            robot: {
                title: "Robot",

                style: "Stile",
                styles: {
                    robot1: "Robot 1",
                    robot2: "Robot 2",
                    robot3: "Robot 3",
                },

                lowGain: "Guadagno Bassi",
                lowFrequency: "Frequenza Bassi",
                lowWidth: "Larghezza Bassi",
                midGain: "Guadagno Medi",
                midFrequency: "Frequenza Medi",
                midWidth: "Larghezza Medi",
                highGain: "Guadagno Alti",
                highFrequency: "Frequenza Alti",
                highWidth: "Larghezza Alti",
                waveform: "Onda",
                pulseWidth: "Larghezza Impulso",
                threshold: "Soglia",
                dryMix: "Mix Secco",
            },

            hardTune: {
                title: "Hard Tune",

                style: "Stile",
                styles: {
                    natural: "Naturale",
                    medium: "Medio",
                    hard: "Forte"
                },

                amount: "Quantità",
                rate: "Rapporto",
                window: "Finestra",

                source: "Fonte"
            }
        },

        sampler: {
            bankTitle: "Banca",
            banks: {
                bankTitle: "Banca",
                bank: {
                    a: "A",
                    b: "B",
                    c: "C"
                },
                buttonTitle: "Tasto",
                buttonLabel: "Tasto per banca {activeBank}",
                buttons: {
                    topLeft: "Alto a Sinistra",
                    topRight: "Alto a Destra",
                    bottomLeft: "Basso a Sinistra",
                    bottomRight: "Basso a Destra",
                },

                functionTitle: "Funzione",
                functionLabel: "Funzione per tasto {activeButton} sulla banca {activeBank}",
                functions: {
                    playNext: "Inizia Riproduzione / Prossimo Campione",
                    playStop: "Inizia Riproduzione / Interrompi Riproduzione",
                    playFade: "Inizia Riproduzione / Sfuma Campione",
                    stopOnRelease: "Interrompi al Rilascio",
                    fadeOnRelease: "Sfuma al Rilascio",
                    loop: "Loop"
                },

                playOrderTitle: "Ordine di Riproduzione",
                playOrderLabel: "Ordine di riproduzione per il tasto {activeButton} sulla banca {activeBank}",
                playOrders: {
                    sequential: "Sequenziale",
                    random: "Casuale",
                },
            },

            samplesTitle: "Campioni",
            samples: {
                samplesTitle: "Campioni",
                samplesLabel: "Campioni per tasto {activeButton} sulla banca {activeBank}",

                // Button at the bottom of the Sample List
                addSample: "+",
                addSampleLabel: "Aggiungi Campione",
                sampleSelector: {
                    parentDirectory: "Cartella Superiore",
                    addButton: "Aggiungi",

                    noSamples: "Al momento non sono presenti campioni nella cartella dei campioni, copiane qualcuno per selezionarli qui!",

                    // Used with Screen Readers
                    directories: "Cartelle",
                    samples: "Campioni",
                },

                gain: "Guadagno",
                waveform: {
                    title: "Onda",

                    // These are primarily for accessibility, but are labels on the various buttons.
                    text: "Onda per {sample}",

                    // The Play / Stop button before the waveform
                    playbackSample: "Riproduci Campione",
                    stopSample: "Interrompi Campione",

                    // Labels for the draggable 'Handles'
                    sampleStart: "Inizio Campione",
                    sampleEnd: "Fine Campione",

                    sampleDeleted: "Il Campione {sampleName} è stato eliminato dal tasto {activeButton} sulla banca {activeBank}",
                    zoomLevel: "Livello di zoom: {level}",
                },

                addSampleWaitTitle: "Attendi",
                addSampleAnalysing: "Attendi mentre il campione viene analizzato.",
                addSampleProgress: "Progresso: {progress}@:message.suffixes.percentage",

                errorTitle: "Errore nell'aggiunta del Campione",
                errorText: "Si è verificato un errore nell'aggiunta del campione alla banca:",

                accessibilityOpenSamplesDirectory: "Apri Cartella Campioni",
                accessibilityAnalysing: "Attendi, analisi del campione in corso. Questo processo potrebbe richiedere fino a due minuti.",
                accessibilityAdded: "Il campione {name} è stato aggiunto al tasto {activeButton} sulla banca {activeBank}."
            }
        },

        // Above: preset mic e regolazione rapida
        micQuick: {
            title: "Regolazione rapida mic",
            profile: "Profilo mic",
            presets: "Preset",
            custom: "Personalizzato",
            view: "Rapido",
            hint: "Ogni cursore muove più impostazioni insieme. Per i dettagli passa a Semplice o Avanzato.",
            control: {
                noise: {name: "Rumore di fondo", desc: "Quanto silenziare tastiera, ventole e stanza quando non parli", low: "Leggero", high: "Forte"},
                warmth: {name: "Calore", desc: "Corpo e profondità della voce", low: "Sottile", high: "Pieno"},
                clarity: {name: "Chiarezza", desc: "Quanto la voce esce nitida e in primo piano", low: "Morbida", high: "Brillante"},
                evenness: {name: "Volume costante", desc: "Avvicina parti sussurrate e urlate", low: "Naturale", high: "Uniforme"},
                sibilance: {name: "Suoni S", desc: "Attenua le S e le Z taglienti", low: "Spento", high: "Forte"},
            },
            preset: {
                broadcast: {name: "Radio", hint: "Voce da radio: bassi pieni, presenza in avanti, compressione decisa"},
                podcast: {name: "Podcast", hint: "Naturale e aperto, gate leggero, compressione morbida"},
                streaming: {name: "Stanza rumorosa", hint: "Gate forte e bassi stretti per tastiere e stanze rumorose"},
            },
        },

        // Above: card for a clicked fader / button
        deviceCard: {
            hint: "Clicca un fader o un tasto per configurarlo · rotella sul fader per il volume · tasto destro per le luci",
            channel: "Canale",
            swapHint: "Se scegli un canale che è su un altro fader (F1–F4), i due vengono scambiati.",
            swapWith: "Scambia con il fader {n}",
            volume: "Volume",
            muted: "In muto",
            muteTo: "Il tasto muto silenzia",
            holdAction: "Pressione lunga: {action}",
            editLights: "Modifica luci",
        },

        quickProfiles: {
            colours: "Colori",
            coloursHint: "Applica le luci di un profilo salvato",
        },

        // Above: profile save state
        saveStatus: {
            saved: "Salvato",
            saving: "Salvataggio…",
            waiting: "Salva dopo il layer 2",
            unsaved: "Modifiche non salvate",
            save: "Salva",
        },

        lighting: {
            // Above: Lighting Studio
            studio: {
                title: "Studio Luci",
                themes: "Temi",
                random: "Sorprendimi",
                clickHint: "Clicca una luce per colorarla. Ctrl o Shift aggiunge alla selezione.",
                preview: "Anteprima",
                previewOn: "Tasti accesi",
                previewOff: "Tasti spenti",
                allFaders: "Tutti i fader",
                allMutes: "Tutti i tasti muto",
                allButtons: "Tutti i tasti",
                everything: "Tutto il dispositivo",
                colours: "Colori",
                effects: "Effetti",
                nothingSelected: "Scegli una parte del GoXLR a sinistra, oppure un tema qui sopra.",
                multiple: "{n} selezionati",
                swap: "Inverti",
                palette: "Colori",
                custom: "Colore personalizzato",
                style: "Stile fader",
                whenOff: "Quando il tasto è spento",
                animation: "Animazione",
                advanced: "Editor avanzato",
                back: "Torna allo studio",
                parts: {
                    fader: "Fader {n}",
                    mute: "Muto {n}",
                    bleep: "Bip",
                    cough: "Muto mic",
                    accent: "Logo",
                },
                slots: {
                    top: "Alto",
                    bottom: "Basso",
                    on: "Acceso",
                    off: "Spento",
                    colour: "Colore",
                },
                styles: {
                    gradient: "Gradiente",
                    meter: "Meter",
                    gradientMeter: "Entrambi",
                    twoColour: "Diviso",
                },
                off: {
                    dimmed: "Attenuato",
                    colour2: "Colore 2",
                    dimmedColour2: "Spento attenuato",
                },
            },

            // These are some common strings that are used in multiple places
            common: {
                colour: "Colore",

                activeColour: "Attivo",
                inactiveColour: "Inattivo",

                inactiveOption: "Opzione Inattiva",
                inactiveOptions: {
                    dimActiveColour: "Riduci Luminosità Colore Attivo",
                    inactiveColour: "Colore Inattivo",
                    dimInactiveColour: "Riduci Luminosità Colore Inattivo"

                },

                applyToAll: "Applica a Tutti",
            },

            global: {
                areas: {
                    title: "Aree",

                    area: "Area",
                    areas: {
                        global: "Globale",
                        accent: "Accenti",
                    },

                    colour: "@:message.lighting.common.colour",
                },

                animations: {
                    title: "Animazioni",

                    mode: "Modalità Animazione",
                    modes: {
                        none: "Nessuna",
                        rainbowRetro: "Arcobaleno Retró",
                        rainbowBright: "Arcobaleno Chiaro",
                        rainbowDark: "Arcobaleno Scuro",
                        simple: "Semplice",
                        ripple: "Onda",
                    },

                    mod1: "Gradiente Mod 1",
                    mod2: "Gradiente Mod 2",

                    waterfall: "Impostazioni Cascata",
                    waterfallOff: "Disabilitata",
                    waterfallDown: "Giù",
                    waterfallUp: "Su",
                },

                // Above: music-reactive lighting
                reactive: {
                    title: "Illuminazione Reattiva",
                    description: "Fa reagire le luci all'audio.",
                    on: "Attiva",
                    off: "Disattiva",
                    mode: "Modalità",
                    source: "Sorgente",
                    colour: "Colore",
                    brightness: "Luminosità",
                    speed: "Velocità",
                    modes: {
                        spectrum: "Spettro",
                        pulse: "Impulso",
                        level: "Livello",
                    },
                    sources: {
                        system: "Sistema",
                        game: "Gioco",
                        music: "Musica",
                        chat: "Chat",
                        broadcast: "Mix Diretta",
                        default: "Uscita Predefinita",
                    },
                },
            },

            mixer: {
                faders: {
                    title: "@:message.configuration.faders.title",
                    channelTitle: "@:message.configuration.faders.channelTitle",
                },

                fader: {
                    title: "Fader",

                    style: "Stile",
                    styles: {
                        gradient: "Gradiente",
                        meter: "Meter",
                    },

                    bottomColour: "Colore Inizio",
                    topColour: "Colore Fine",

                    accessibilityTitle: "Impostazioni Fader per {channel}",
                },

                screen: {
                    title: "Schermo",
                    backgroundColour: "Colore di Sfondo",
                    icons: "Icone",
                    iconNone: "-- NESSUNA --",

                    optionsTitle: "Opzioni",
                    options: {
                        showNumber: "Mostra Numbero",
                        invertDisplay: "Inverti Schermo",
                        text: "Testo",

                        accessibilityText: "Testo da mostrare sullo schermo di GoXLR"
                    }
                },

                mute: {
                    // Pretty much all other fields for this area come from 'Common'
                    title: "Muto",
                    accessibilityTitle: "Impostazioni Muto per {channel}"
                }
            },

            effects: {
                preset: {
                    title: "Tasti Preset",
                    presetTitle: "Preset"
                },

                encoders: {
                    title: "Manopole",

                    encoder: "Manopola",
                    encoders: {
                        reverb: "Riverbero",
                        echo: "Eco",
                        pitch: "Tono",
                        gender: "Genere",
                    },

                    leftColour: "Colore Sinistro",
                    rightColour: "Colore Destro",
                    knobColour: "Colore Manopola"
                },

                buttons: {
                    title: "Tasti Effetto",

                    effectTitle: "Effetto",
                    effect: {
                        megaphone: "Megafono",
                        robot: "Robot",
                        hardTune: "Hardtune",
                        fx: "Fx"
                    }
                },
            },
            sampler: {
                title: "Banca",

                buttonsTitle: "Tasti",
                buttons: {
                    a: "A",
                    b: "B",
                    c: "C"
                },

                active: "Attivo / Caricato",
                empty: "Campione Vuoto",
                inactive: "Banca Inattiva",
            },

            cough: {
                title: "Tasti Tosse/Bip",

                buttonsTitle: "Tasti",
                buttons: {
                    bleep: "Bip",
                    cough: "Tosse",
                }
            },
        },

        routing: {
            // There are (frustratingly) some minor differences between how channels appear in the routing table,
            // and how they appear in the Mixer, these changes also fall under the hood at the Utility level, so
            // we'll define all the channels here, and 'fix' anything which needs adjustment.
            title: "Routing",
            quick: {
                title: "Interruttori rapidi",
                hearMic: "Senti la tua voce",
                musicStream: "Musica in live",
                gameStream: "Gioco in live",
                chatStream: "Chat in live",
                systemStream: "Suoni di sistema in live",
                musicChat: "Musica alla chat vocale",
                gameChat: "Gioco alla chat vocale",
            },
            hints: {
                Headphones: "cosa senti tu",
                BroadcastMix: "cosa sente la live",
                ChatMic: "cosa sente la chat vocale",
                Sampler: "cosa registra il campionatore",
                LineOut: "uscita line out",
            },

            input: "Ingressi",
            inputs: {
                Microphone: "@:message.channels.Mic",
                Chat: "Chat",
                Music: "@:message.channels.Music",
                Game: "@:message.channels.Game",
                Console: "@:message.channels.Console",
                LineIn: "@:message.channels.LineIn",
                System: "@:message.channels.System",
                Samples: "@:message.channels.Sample",
            },

            output: "Uscite",
            outputs: {
                Headphones: "@:message.channels.Headphones",
                BroadcastMix: "@:message.channels.StreamMix",
                ChatMic: "@:message.channels.ChatMic",
                Sampler: "@:message.channels.Sampler",
                LineOut: "@:message.channels.LineOut",
                VOD: "@:message.channels.VOD",
            }
        },

        system: {
            title: "Sistema",

            powerButton: "Azione Alimentazione",
            power: {
                shutdownTitle: "Azioni di Spegnimento",
                shutdownDescription: "Queste azioni verranno eseguite quando GoXLR Above viene chiusa in maniera pulita.",

                sleepTitle: "Azioni Modalità Riposo",
                sleepDescription: "Queste azioni verranno eseguite quando il computer va in Modalità Riposo.",

                wakeTitle: "Azioni di Risveglio",
                wakeDescription: "Queste azioni verranno eseguite quando il computer si risveglia dalla Modalità Riposo",

                settingsError: "Sembra che la Configurazione sia stata modificata manualmente. Al fine di evitare comportamenti inattesi, questa sezione è stata disabilitata. Per resettare completamente le Azioni di Spegnimento, premi il tasto qui sotto",
                settingsReset: "Resetta Azioni di Spegnimento",

                power_options: {
                    reload: "Ricarica Impostazioni",
                    saveProfile: "Salva Profilo",
                    loadProfile: "Carica Profilo Completo",
                    loadColourProfile: "Carica Colori Profilo",
                    saveMicProfile: "Salva Profilo Microfono",
                    loadMicProfile: "Carica Profilo Microfono",
                }
            },

            deviceButton: "Impostazioni Dispositivo",
            device: {
                holdDuration: "Durata pressione Tasto Muto per mutare verso Tutti",
                mix2Behaviour: "Comportamento {mix}",
                autosave: "Salva automaticamente le modifiche al profilo",
                autosaveAccessibility: "Salva profilo e profilo mic un paio di secondi dopo ogni modifica",
                vodRoutable: "Instradabile",
                vodStreamNoMusic: "Stream Mix (senza musica)",
                holdDurationAccessibility: "La durata in millisecondi per cui bisogna tenere premuto il tasto Muto per mutare verso tutti i canali",

                sampleBuffer: "Buffer di pre-registrazione del Campionatore (in secondi)",
                sampleBufferAccessibility: "La durata in secondi che il Campionatore registerà prima che il tasto venga premuto.",

                voiceDeafen: "Muta verso Tutti su Chat Vocale muta anche Mic verso Mic Chat",
                voiceDeafenAccessibility: "Quando muti Chat Vocale verso tutti i canali, muta anche Mic verso Mic Chat",

                monitorWithFx: "Attiva/Disattiva monitoraggio microfono con tasto FX",
                monitorWithFxAccessibility: "Attiva monitoraggio microfono quando FX è attivo",

                resetSampleFunctionOnClear: "Resetta Funzione Campionatore al Cancellamento",
                resetSampleFunctionOnClearAccessibility: "Resetta il Campionatore a Inizia Riproduzione / Prossimo Campione al Cancellamento",

                lockFaders: "Blocca posizioni fader quando Muta verso Tutti viene attivato",
                lockFadersAccessibility: "Disabilita il movimento dei fader quando viene attivato Muta verso Tutti",
            },

            settingsButton: "Impostazioni",
            settings: {
                accentFollowsLighting: "Il colore dell'app segue le luci del GoXLR",
                sections: {
                    device: "Dispositivo",
                    app: "App",
                },
                firmwareSource: "Canale aggiornamenti firmware",
                firmwareSources: {
                    live: "Stabile",
                    beta: "Beta"
                },
                language: "Lingua",
                useSystem: "Usa Lingua di Sistema (se disponibile)",

                uiHandler: "Gestore UI",
                uiHandlers: {
                    browser: "Browser",
                    app: "App",
                    custom: "Personalizzato"
                },


                logLevel: "Livelli di Log (richiede il riavvio)",
                logLevels: {
                    off: "Disabilitato",
                    error: "Errori",
                    warn: "Avvisi",
                    info: "Info",
                    debug: "Debug",
                    trace: "Traccia"

                    // OFF / ERROR / WARN / INFO / DEBUG / TRACE
                },

                allowNetworkAccess: "Consenti accesso di Rete all'UI (richiede il riavvio)",
                allowNetworkAccessAccessibility: "Consente di accedere all'interfaccia utente tramite altri dispositivi sulla rete locale",

                autoStart: "Avvio automatico al Login",
                autoStartAccessibility: "Avvia GoXLR Above quando l'utente esegue l'accesso",

                showOnLaunch: "Mostra l'UI al Avvio",
                showOnLaunchAccessibility: "Mostra l'UI all'avvio automaticamente",

                showTray: "Mostra icona Barra di Sistema (richiede il riavvio)",
                showTrayAccessibility: "Mostra l'icona di GoXLR Above nella Barra di Sistema",

                ttsOnButton: "Sintesi Vocale alla pressione dei tasti",
                ttsOnButtonAccessibility: "Sintesi Vocale dello stato dei tasti quando premuti, tramite screen reader o TTS di sistema",

                recoverDefaults: "Ripristina Predefiniti",
                recoverOptions: {
                    profiles: "Profili",
                    micProfiles: "Profili Microfono",
                    icons: "Icone",
                    presets: "Preset"
                },

                shutdownUtility: "Chiudi GoXLR Above"
            },

            // Above: button actions
            // Above: sidebar group headings
            rail: {
                profiles: "Profili",
                controls: "Controlli",
                device: "Dispositivo",
                support: "Supporto",
            },

            buttonActions: {
                muteHold: "Tieni premuto per Muta Tutto",
                muteHoldHint: "Standard GoXLR: tenendo premuto un tasto muto il canale si silenzia ovunque",
                mainFaders: "Fader principali",
                mainFadersHint: "Cosa controlla normalmente ogni fader. Se scegli un canale già su un altro fader, i due vengono scambiati.",
                mainFadersLocked: "Torna al livello 1 per cambiare i fader principali.",
                swapWith: "{channel} (scambia con fader {n})",
                general: "Generale",
                off: "Spento",
                layerSummary: "{channels}",
                padsSummary: "{n} su 4 impostati",
                title: "Azioni Tasti",
                enable: "Attiva azioni tasti",
                enableHint: "Dai ai tasti del GoXLR azioni extra quando li tieni premuti. Tutto resta spento finché non lo attivi.",
                holdTime: "Tieni premuto per",
                seconds: "{n}s",
                buttons: "Tasti",
                faderMute: "Muto fader {n}",
                bleep: "Bip",
                micMute: "Muto mic",
                action: "Azione",
                actions: {
                    None: "Nessuna",
                    ToggleFaderLayer: "Cambia livello fader",
                    ToggleSoundboardMode: "Modalità soundboard",
                    SoundboardStop: "Ferma tutti i suoni",
                    PressShortcut: "Premi una scorciatoia da tastiera",
                },
                shortcutPlaceholder: "es. ctrl+shift+space",
                shortcutHint: "Tasti uniti da +, come ctrl+shift+space o alt+f9.",
                bleepDisabled: "Il tasto Bip non emette il bip",
                bleepDisabledHint: "Usa il tasto Bip solo per la sua azione.",
                layerTitle: "Secondo livello fader",
                layerHint: "Tenendo premuto il tasto livello, i fader passano a questi canali. Ogni fader prende il controllo di un canale solo dopo che lo muovi oltre il suo livello. I fader in muto mantengono il loro canale.",
                fader: "Fader {n}",
                layerColour: "Colore fader nel livello 2",
                padsTitle: "Pad modalità soundboard",
                padsHint: "Con la modalità soundboard attiva, i quattro tasti muto dei fader riproducono questi suoni.",
                pad: "Pad {n}",
                noSound: "Nessun suono",
                layerActive: "Livello 2 attivo",
                soundboardActive: "Modalità soundboard attiva",
                shortHoldNote: "I tasti muto con un'azione mutano ancora verso Tutti, deciso quando li rilasci.",
            },

            // Above: soundboard
            soundboard: {
                title: "Soundboard",
                empty: "Ancora nessun suono. Usa Aggiungi suoni o trascina qui dei file audio.",
                playing: "{count} in riproduzione",
                idle: "Nessun suono in riproduzione",
                stopAll: "Ferma tutto",
                search: "Cerca suoni",
                add: "Aggiungi suoni",
                edit: "Modifica",
                done: "Fatto",
                editHint: "Clicca un suono per modificarlo · trascina per riordinare",
                name: "Nome",
                icon: "Icona",
                colour: "Colore",
                volume: "Volume",
                test: "Prova",
                hide: "Nascondi",
                delete: "Elimina",
                deleteConfirm: "Clicca di nuovo per eliminare il file",
                moveLeft: "Sposta a sinistra",
                moveRight: "Sposta a destra",
                drop: "Rilascia per aggiungere i suoni",
                uploading: "Aggiunta di {count} suoni…",
                uploaded: "{count} suoni aggiunti.",
                skipped: "{count} file ignorati (solo WAV, MP3, OGG, FLAC).",
                uploadFailed: "Impossibile aggiungere il suono: {error}",
            },

            switchDevice: "Cambia Dispositivo",
            selectDevice: "Seleziona Dispositivo",

            aboutButton: "Informazioni GoXLR",
            about: {
                serial: "Seriale",
                utilityVersion: "Versione Utility",
                driverVersion: "Versione Driver",
                hardwareVersion: "Versione Hardware",

                firmware: "Firmware",
                dice: "DICE",
                fpga: "FPGA"
            },

            licenses: "Licenze",
            help: "Aiuto",
        },

        // Strings used in Profile and Microphone Profile Management.
        profileManager: {
            // Accessibility Titles for the buttons at the bottom of the Profile List
            saveProfileName: "Salva Profilo {profileName}",
            createProfile: "Crea Profilo",

            // Dialog Popup when clicking 'Create Profile' Button
            newTitle: "Origine del Nuovo Profilo",
            newQuestion: "Vuoi creare un nuovo profilo da quello predefinito o dalle impostazioni correnti?",
            newDefaultButton: "Predefinito",
            newCurrentButton: "Impostazioni Correnti",
            newCancelButton: "@:message.modalButtons.cancel",

            // Dialog Popup when hitting the 'Save Profile' button
            overwriteTitle: "Conferma di Sovrascrizione",
            overwriteQuestion: "Confermi di voler sovrascrivere il profilo {activeProfile}?",
            overwriteYes: "@:message.modalButtons.yes",
            overwriteNo: "@:message.modalButtons.no",

            // Dialog Popup when clicking the 'Delete' Menu Item
            deleteTitle: "Conferma di Eliminazione",
            deleteQuestion: "Confermi di voler eliminare il profilo {profileName}?",
            deleteYes: "@:message.modalButtons.yes",
            deleteNo: "@:message.modalButtons.no",

            // Dialog prompting for a new Profile Name
            newNameTitle: "inserisci Nuovo Nome Profilo",
            newNamePlaceHolder: "Nuovo Nome",
            newNameOk: "@:message.modalButtons.ok",
            newNameCancel: "@:message.modalButtons.cancel",

            // Dialog Popup when attempting to delete the active profile
            deleteCurrentErrorTitle: "Impossibile Eliminare",
            deleteCurrentErrorMessage: "Non è possibile eliminare il profilo attivo.",

            // Items in the Popup Menu on Profiles
            menuLoadProfile: "Carica Profilo",
            menuLoadProfileColours: "Carica Solo i Colori",
            menuDeleteProfile: "Elimina Profilo",


            // Accessibility Messages (these are announced to screen readers)
            accessibilityLoadedProfile: "Il profilo {profileName} è stato caricato",
            accessibilityLoadedColours: "I colori del profilo {profileName} sono stati caricati",
            accessibilityCreatedProfile: "Il profilo {profileName} è stato creato",
            accessibilitySavedProfile: "Il profilo {profileName} è stato salvato",
            accessibilitySavedProfileAs: "Il profilo {profileName} è stato salvato con nome {newProfileName}",
            accessibilityProfileDeleted: "Il profilo {profileName} è stato eliminato",
            accessibilityActiveProfile: "Profilo Attivo",
            accessibilityDropMenuTitle: "Opzioni per {profileName}",
            accessibilityOpenProfileDirectory: "Apri Cartella Profili",
            accessibilityOpenMicProfileDirectory: "Apri Cartella Profili Microfono",
        },
    }
}
