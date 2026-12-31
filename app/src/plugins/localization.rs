//! Spanish display strings for built-in plugins. IDs and persisted setting values remain unchanged.

use super::Def;

fn spanish(locale: &str) -> bool {
    matches!(locale, "es" | "es-ES")
}

pub(crate) fn description(def: &Def) -> &'static str {
    if spanish(dc_intl::locale()) {
        spanish_description(def.id).unwrap_or(def.description)
    } else {
        def.description
    }
}

fn spanish_description(id: &str) -> Option<&'static str> {
    Some(match id {
        "AccountPanelServerProfile" => {
            "Haz clic derecho en el panel inferior izquierdo de tu cuenta para ver tu perfil en el servidor actual."
        }
        "AddAttachments" => "Permite añadir archivos adjuntos al editar mensajes.",
        "AltKrispSwitch" => {
            "Hace que el selector de supresión de ruido alterne entre Ninguna y Krisp."
        }
        "AlwaysAnimate" => "Anima todos los elementos compatibles con animación.",
        "AlwaysExpandProfiles" => "Abre siempre los perfiles en su ventana completa.",
        "AlwaysTrust" => "Elimina las advertencias de dominios no fiables y archivos sospechosos.",
        "Animalese" => "Reproduce sonidos de Animal Crossing por cada mensaje enviado.",
        "AnonymiseFileNames" => "Anonimiza los nombres de los archivos subidos.",
        "AtSomeone" => "Menciona a una persona al azar.",
        "AutoDNDWhilePlaying" => "Actualiza tu estado automáticamente al iniciar juegos.",
        "AutoJumpToMessage" => {
            "Cambia al canal de una nueva notificación de mensaje, incluso con Gravecord en segundo plano."
        }
        "AutoZipper" => {
            "Comprime automáticamente los archivos y carpetas indicados antes de subirlos a Discord."
        }
        "BannersEverywhere" => "Muestra los banners en la lista de miembros.",
        "BetterActivities" => {
            "Muestra iconos de actividad en la lista de miembros y permite ver todas las actividades."
        }
        "BetterAudioPlayer" => {
            "Añade un espectrograma y un osciloscopio a los reproductores de archivos de audio."
        }
        "BetterBackreading" => {
            "Mejora la lectura de mensajes antiguos con búferes mayores, cantidades configurables, posiciones guardadas y acceso rápido al presente."
        }
        "BetterBanReasons" => {
            "Crea motivos de expulsión personalizados y permite mostrar un campo de texto por defecto."
        }
        "BetterBlockedUsers" => {
            "Permite buscar usuarios bloqueados, seleccionar sus nombres, omitir el aviso de perfil bloqueado y agrupar mensajes bloqueados o ignorados."
        }
        "BetterCommands" => "Añade diversas mejoras al sistema de comandos.",
        "BetterFolders" => {
            "Muestra las carpetas de servidores en una barra lateral propia y añade mejoras."
        }
        "BetterForwards" => {
            "Añade utilidades de reenvío, omisión del filtro NSFW y mejoras de interfaz."
        }
        "BetterGifAltText" => {
            "Sustituye el texto alternativo «GIF» por las etiquetas o el nombre del archivo."
        }
        "BetterGifPicker" => "Abre por defecto la categoría de GIF favoritos.",
        "BetterImageEditor" => {
            "Guarda tus imágenes en el editor de avatar y banner y recuerda sus recortes."
        }
        "BetterInvites" => {
            "Muestra la caducidad de las invitaciones, el perfil del remitente y una vista previa del servidor al pulsar su nombre."
        }
        "BetterMutualServers" => {
            "Muestra roles y fechas de entrada en la lista de servidores en común."
        }
        "BetterPlusReacts" => {
            "La cantidad de signos + antes del emoji indica a qué mensaje añadir la reacción."
        }
        "BetterPollDetails" => {
            "Muestra porcentajes y número de votos antes de votar o de que termine la encuesta, sin impedir la votación."
        }
        "BetterQuickReact" => {
            "Mejora los botones de reacción rápida del menú contextual de mensajes."
        }
        "BetterRoleContext" => {
            "Añade opciones para copiar el color, editar el rol y ver su icono al hacer clic derecho."
        }
        "BetterRoleDot" => {
            "Permite copiar el color al pulsar el punto del rol y combinar los puntos con nombres de colores."
        }
        "BetterSearch" => {
            "Añade opciones de búsqueda de mensajes que normalmente no están disponibles."
        }
        "BetterSessions" => {
            "Mejora la lista de dispositivos conectados con nombres personalizados, fechas y avisos de inicio de sesión."
        }
        "BetterUploadButton" => "Sube archivos con un clic y abre el menú con clic derecho.",
        "BiggerStreamPreview" => "Permite ampliar las vistas previas de las retransmisiones.",
        "BlockKeywords" => {
            "Bloquea mensajes con palabras clave definidas por el usuario como si su remitente estuviera bloqueado."
        }
        "BlurNSFW" => "Difumina los archivos adjuntos de canales NSFW hasta pasar el ratón.",
        "BypassPinPrompt" => "Omite la confirmación del PIN al usar las funciones de fijación.",
        "BypassStatus" => {
            "Permite recibir notificaciones de fuentes concretas durante No molestar. Configúralas con clic derecho en usuarios, canales o servidores."
        }
        "CallTimer" => {
            "Añade temporizadores de llamada para los usuarios de voz y el estado de conexión."
        }
        "CancelFriendRequest" => {
            "Permite cancelar solicitudes de amistad enviadas desde los perfiles."
        }
        "ChannelBadges" => "Añade distintivos a los canales según su tipo.",
        "ChannelTabs" => "Abre canales en pestañas y marcadores, como en un navegador.",
        "CharacterCounter" => "Añade un contador de caracteres al cuadro de escritura.",
        "CleanChannelName" => {
            "Elimina emojis y adornos de los nombres de canales y restaura el original al editarlos."
        }
        "CleanerChannelGroups" => {
            "Oculta todos los canales de categorías plegadas, incluidos los que tienen mensajes sin leer."
        }
        "ClearURLs" => {
            "Elimina parámetros de seguimiento de los enlaces en mensajes enviados y editados."
        }
        "ClickableRoles" => {
            "Pulsa un rol en perfiles o listas de miembros para ver quién lo tiene."
        }
        "ClientSideBlock" => "Permite ocultar localmente casi todo el contenido de un usuario.",
        "ClientTheme" => "Añade colores personalizados al tema del cliente.",
        "ClipsEnhancements" => {
            "Añade opciones de FPS, duración personalizada y etiquetado RPC a los clips."
        }
        "ClipUpload" => "Añade un botón para subir un vídeo local como clip de Discord.",
        "CollapsibleUI" => {
            "Permite plegar elementos de la interfaz y separar el panel de usuario como ventana flotante."
        }
        "ColorSighted" => {
            "Elimina los iconos de estado adaptados al daltonismo, como en Discord de 2015 a 2017."
        }
        "CommandPalette" => {
            "Paleta de comandos al estilo de Raycast para ejecutar acciones desde cualquier parte."
        }
        "ContentWarning" => "Difumina las palabras indicadas hasta pasar el ratón o pulsarlas.",
        "CopyEmojiMarkdown" => "Permite copiar emojis como texto con formato de Discord.",
        "CopyFileContents" => {
            "Añade un botón para copiar el contenido de archivos de texto adjuntos."
        }
        "CopyProfileColors" => "Copia al portapapeles los colores degradados de perfiles.",
        "CopyStatusUrls" => "Copia la URL del estado de un usuario mediante clic derecho.",
        "CopyUserMention" => {
            "Añade una opción para copiar la mención del usuario en su menú contextual. Funciona mejor con ValidUser."
        }
        "CopyUserURLs" => "Añade la opción de copiar el enlace de un usuario.",
        "CursorBuddy" => "Añade un personaje animado que sigue el cursor.",
        "CustomFolderIcons" => {
            "Personaliza los iconos de carpetas de servidores con imágenes PNG u otros formatos."
        }
        "CustomIdle" => "Configura el tiempo hasta el estado Ausente o desactívalo.",
        "CustomRPC" => "Añade una actividad personalizada al perfil mediante Rich Presence.",
        "CustomSounds" => {
            "Personaliza los sonidos de la interfaz y sustituye sonidos individuales por archivos de audio."
        }
        "CustomStatusTimeouts" => "Añade duraciones configurables al menú de estado.",
        "CustomTimestamps" => "Personaliza las fechas y horas de mensajes y ayudas emergentes.",
        "CustomUserColors" => "Asigna colores personalizados a usuarios.",
        "Dearrow" => {
            "Reduce el sensacionalismo de títulos y miniaturas de YouTube mediante DeArrow."
        }
        "Declutter" => {
            "Elimina elementos secundarios de la interfaz, como efectos de perfil, tienda y mejoras de servidor."
        }
        "DecodeBase64" => "Decodifica contenido Base64 y copia el texto resultante.",
        "Decor" => "Crea decoraciones de avatar personalizadas o elige una de las disponibles.",
        "DisableCallIdle" => "Mantiene una llamada privada cuando estás solo en ella.",
        "DisableCameras" => "Desactiva las cámaras por defecto en las llamadas.",
        "DiscordDevBanner" => {
            "Muestra el banner de desarrollo de Discord con el identificador de compilación."
        }
        "DontRoundMyTimestamps" => "Redondea siempre hacia abajo las fechas relativas.",
        "DownloadAllAttachments" => {
            "Añade un botón para descargar todos los adjuntos de un mensaje a la vez."
        }
        "DraftNavigator" => {
            "Busca borradores sin enviar, previsualiza su contenido y abre el canal."
        }
        "DragFavoriteEmotes" => "Reordena los emojis favoritos arrastrándolos.",
        "Dragify" => {
            "Arrastra usuarios, canales o servidores al chat para insertar menciones o invitaciones."
        }
        "DuplicateCategory" => "Añade una opción para duplicar categorías con sus permisos.",
        "EquibopStreamFixes" => {
            "Intenta solucionar problemas de calidad de retransmisión en Equibop ajustando el codificador y sus límites."
        }
        "EquicordToolbox" => "Añade una caja de herramientas de plugins en la cabecera del canal.",
        "Equissant" => "Reproduce un sonido de cruasán tras una cantidad configurable de clics.",
        "EquiTweaks" => "Recopilación de pequeños ajustes y correcciones para Discord.",
        "ExitSounds" => "Reproduce sonidos de la mesa de sonido al desconectarte de voz.",
        "Experiments" => "Da acceso a experimentos y funciones de desarrollo de Discord.",
        "ExportMessages" => "Permite exportar mensajes a un archivo.",
        "ExpressionCloner" => {
            "Añade opciones para clonar, editar, borrar, copiar y guardar emojis y stickers."
        }
        "FakeNitro" => {
            "Permite enviar emojis y stickers alternativos, usar temas Nitro y retransmitir con calidad Nitro."
        }
        "FakeProfileThemes" => {
            "Permite personalizar colores del perfil codificándolos en la biografía."
        }
        "FastDeleteChannels" => {
            "Muestra un icono de papelera en los canales al mantener pulsada la tecla configurada."
        }
        "FavoriteAnything" => {
            "Guarda archivos adjuntos como favoritos y accede a ellos desde el selector de expresiones."
        }
        "FavoriteEmojiFirst" => {
            "Prioriza los emojis favoritos en el autocompletado y permite alias."
        }
        "FileUpload" => "Sube archivos a servicios de alojamiento como Zipline, Nest, S3 y WebDAV.",
        "FindReply" => "Salta a la primera respuesta de un mensaje en el canal.",
        "FixCodeblockGap" => "Elimina el espacio entre bloques de código y el texto inferior.",
        "FixFileExtensions" => {
            "Corrige extensiones de archivo cuando es posible mediante un formato compatible."
        }
        "FixImagesQuality" => "Carga las imágenes en su resolución original.",
        "FixSpotifyEmbeds" => "Permite ajustar el volumen de los reproductores de Spotify.",
        "FixYoutubeEmbeds" => {
            "Permite mostrar vídeos de YouTube cuyo reproductor integrado está bloqueado en Discord."
        }
        "FollowVoiceUser" => "Sigue a un amigo en el chat de voz.",
        "FontLoader" => "Carga fuentes de Google Fonts.",
        "FrequentQuickSwitcher" => "Prioriza tus canales más frecuentes en el selector rápido.",
        "FriendCodes" => "Genera, copia y revoca códigos de amistad desde Añadir amigo.",
        "FriendInvites" => {
            "Crea y gestiona enlaces de invitación de amistad mediante comandos de barra."
        }
        "FriendshipRanks" => {
            "Añade distintivos que muestran cuánto dura tu amistad con un usuario."
        }
        "FriendTags" => {
            "Filtra amigos por etiquetas personalizadas en el selector rápido mediante &."
        }
        "FullSearchContext" => {
            "Restaura todas las opciones esperadas en el menú contextual de resultados de búsqueda."
        }
        "FullVCPFP" => "Hace que los avatares ocupen toda la tarjeta de voz.",
        "GameActivityToggle" => {
            "Añade un botón junto al micrófono para activar o desactivar la actividad de juego. Haz clic derecho para alternar la actividad de Spotify."
        }
        "Ghosted" => "Muestra un fantasmita si no respondes a los mensajes privados.",
        "GifCollections" => "Permite crear colecciones de GIF.",
        "GifMaker" => {
            "Crea GIF y añade subtítulos desde contenido multimedia del chat o el selector."
        }
        "GifPaste" => "Inserta el enlace del GIF en el cuadro de escritura sin enviarlo.",
        "GitHubRepos" => "Muestra los repositorios públicos de GitHub de un usuario en su perfil.",
        "GlobalBadges" => "Añade distintivos globales de otros clientes modificados.",
        "GoogleThat" => "Añade un comando para enviar enlaces de búsqueda.",
        "GreetStickerPicker" => {
            "Permite elegir cualquier sticker de saludo haciendo clic derecho en el botón de saludo."
        }
        "GuildPickerDumper" => "Añade un menú para descargar emojis y stickers de un servidor.",
        "HideChatButtons" => "Permite ocultar botones del chat.",
        "HideMedia" => {
            "Oculta adjuntos y contenido integrado en mensajes concretos mediante un botón."
        }
        "HideMessages" => "Oculta temporalmente mensajes y conversaciones hasta reiniciar.",
        "HideServers" => {
            "Permite ocultar servidores de la lista y del selector rápido mediante clic derecho."
        }
        "HomeTyping" => {
            "Convierte el botón de inicio en un indicador cuando alguien escribe en tus mensajes privados."
        }
        "HopOn" => {
            "Abre una URL configurable cuando un mensaje coincide con una expresión regular en el canal actual."
        }
        "Husk" => "Añade un botón Husk con emoji configurable.",
        "IdleAutoRestart" => {
            "Reinicia el cliente tras un tiempo configurable de inactividad, excepto durante llamadas de voz."
        }
        "IgnoreActivities" => {
            "Oculta actividades concretas de tu estado. Configúralas desde Juegos registrados, Actividades o los ajustes generales."
        }
        "IgnoreCalls" => {
            "Permite ignorar llamadas de usuarios o conversaciones grupales concretas."
        }
        "ImageFilename" => "Muestra el nombre de imágenes y GIF al pasar el ratón.",
        "ImageLink" => "Conserva visibles los enlaces a imágenes aunque sean el único contenido.",
        "ImageZoom" => "Amplía imágenes y GIF con la rueda del ratón y ajusta la lupa con Mayús.",
        "ImplicitRelationships" => "Muestra relaciones implícitas en la pestaña Amigos.",
        "Ingtoninator" => "Añade el sufijo «ington» a una palabra aleatoria del mensaje.",
        "InRole" => {
            "Consulta los miembros de un rol mediante su menú contextual o el comando /inrole."
        }
        "InstantScreenshare" => {
            "Comparte pantalla al entrar en un canal de voz con fuentes de escritorio, ventanas o dispositivos de vídeo."
        }
        "InvisibleChat" => "Cifra mensajes de forma discreta.",
        "InviteDefaults" => "Personaliza los valores iniciales al crear invitaciones.",
        "IrcColors" => "Asigna colores únicos a los nombres del chat, como en IRC.",
        "IRememberYou" => {
            "Guarda localmente los contactos y servidores con los que has interactuado."
        }
        "JumpTo" => "Añade opciones para saltar al principio o al final de una conversación.",
        "JumpToTop" => "Añade un botón para ir al primer mensaje de un canal.",
        "KeepCurrentChannel" => {
            "Intenta volver al canal anterior al cambiar de cuenta o cargar Discord."
        }
        "KeyboardNavigation" => "Permite navegar por la interfaz con el teclado.",
        "KeyboardSounds" => "Reproduce sonidos de Opera GX u osu! al escribir.",
        "KeywordNotify" => {
            "Avisa cuando un mensaje coincide con palabras clave o expresiones regulares."
        }
        "LastActive" => {
            "Permite saltar al último mensaje activo propio o de otro usuario en un canal o servidor."
        }
        "LastOnline" => {
            "Muestra cuándo se vio por última vez conectado a un usuario ausente desde que abriste la aplicación. No guarda ni envía datos."
        }
        "LimitlessScreenshare" => {
            "Añade un control deslizante de resolución y FPS al compartir pantalla."
        }
        "LoadingQuotes" => "Sustituye las frases de carga de Discord.",
        "LoginWithQR" => "Permite iniciar sesión en otro dispositivo escaneando un código QR.",
        "MarkdownTables" => "Representa correctamente las tablas Markdown en los mensajes.",
        "MediaPlaybackSpeed" => {
            "Permite cambiar la velocidad de reproducción de contenido multimedia, incluida la predeterminada."
        }
        "MemberCount" => {
            "Muestra miembros conectados, miembros totales y usuarios en voz en la lista de miembros y su ayuda emergente."
        }
        "MentionAvatars" => "Muestra avatares e iconos de rol dentro de las menciones.",
        "MessageBurst" => {
            "Fusiona mensajes enviados dentro de un intervalo si nadie ha enviado un mensaje entre ellos."
        }
        "MessageClickActions" => {
            "Personaliza las acciones al pulsar mensajes, como borrar con Retroceso o editar y responder con doble clic."
        }
        "MessageColors" => {
            "Muestra colores correspondientes a códigos como #FF0042 en los mensajes."
        }
        "MessageFetchTimer" => "Muestra cuánto ha tardado en cargarse el historial del canal.",
        "MessageLatency" => "Indica los mensajes que han tardado al menos N segundos en enviarse.",
        "MessageLinkEmbeds" => "Añade una vista previa de los mensajes enlazados.",
        "MessageLinkTooltip" => {
            "Muestra la vista previa de mensajes enlazados en una ayuda emergente."
        }
        "MessageLogger" => "Registra temporalmente los mensajes borrados y editados.",
        "MessageLoggerEnhanced" => {
            "Mejora MessageLogger con historial de ediciones, detección de menciones borradas y otras funciones."
        }
        "MessageNotifier" => "Muestra avisos cuando los usuarios seleccionados envían mensajes.",
        "MessagePeek" => {
            "Muestra el último mensaje y su fecha en la lista de conversaciones privadas."
        }
        "MessageTags" => "Permite crear comandos de barra y etiquetas personalizados.",
        "MessageTranslate" => {
            "Traduce mensajes automáticamente a tu idioma, con caché, ajustes por canal y otras opciones."
        }
        "MicLoopbackTester" => {
            "Añade un interruptor en el panel de usuario para escuchar y probar tu micrófono."
        }
        "MoreCommands" => "Añade diversos comandos divertidos y útiles.",
        "MoreStickers" => "Añade paquetes de stickers de otras plataformas, como LINE.",
        "MoreUserTags" => {
            "Añade etiquetas de webhooks y roles de moderación, como propietario y administrador."
        }
        "Moyai" => {
            "Reproduce un efecto de sonido de Moyai al enviar, reaccionar o usar el emoji como efecto de voz."
        }
        "MusicControls" => {
            "Controles de música y letras sincronizadas de Spotify y Tidal en el panel de cuenta."
        }
        "MusicRichPresence" => "Muestra la actividad musical de Last.fm y ListenBrainz.",
        "MuteChannelMentions" => {
            "Oculta los distintivos de menciones de los canales seleccionados y sus servidores. No envía datos a Discord."
        }
        "MutedServersActivityBadge" => {
            "Mantiene visible el distintivo de actividad de servidores silenciados."
        }
        "MutualGroupDMs" => "Muestra las conversaciones grupales en común en los perfiles.",
        "NewGuildSettings" => {
            "Silencia automáticamente servidores nuevos y aplica otros ajustes al entrar."
        }
        "NewPluginsManager" => "Destaca y avisa cuando se añaden plugins o ajustes.",
        "NoBlockedMessages" => "Oculta completamente del chat los mensajes bloqueados o ignorados.",
        "NoF1" => "Desactiva el atajo de ayuda F1.",
        "NoMosaic" => "Elimina el mosaico de imágenes.",
        "NoNitroUpsell" => {
            "Oculta las promociones de Nitro haciendo que el cliente crea que tienes Nitro."
        }
        "NoPendingCount" => {
            "Oculta el contador de solicitudes de amistad, mensajes y ofertas Nitro."
        }
        "NoProfileThemes" => {
            "Oculta los temas de perfil Nitro de todos los usuarios salvo el tuyo."
        }
        "NoReplyMention" => "Desactiva por defecto las menciones al responder.",
        "NoRoleHeaders" => "Elimina los encabezados de roles de la lista de miembros.",
        "NoRPC" => "Desactiva el servidor RPC de Discord.",
        "NoServerEmojis" => "No muestra emojis del servidor en el menú de autocompletado.",
        "NoSystemBadge" => {
            "Desactiva el contador de no leídos de la barra de tareas y la bandeja del sistema."
        }
        "NotificationTitle" => "Hace más informativas las notificaciones de escritorio.",
        "NotificationVolume" => {
            "Configura por separado el volumen de notificaciones y sonidos de la aplicación."
        }
        "NoTypingAnimation" => "Muestra los puntos del indicador de escritura sin animación.",
        "OnePingPerDM" => {
            "Reproduce un único aviso sonoro por usuario con mensajes privados sin leer. Lee los mensajes para restablecer el límite."
        }
        "OpenInApp" => "Abre enlaces en sus aplicaciones correspondientes en lugar del navegador.",
        "OrbolayBridge" => {
            "Conecta con Orbolay, una aplicación que debes instalar y abrir para ver tu llamada sobre los juegos."
        }
        "OverrideForumDefaults" => "Personaliza el diseño inicial y el orden de los foros.",
        "PartyMode" => "Añade efectos de movimientos y confeti mientras escribes en el chat.",
        "PasscodeLock" => {
            "Solicita un PIN de 6 dígitos al iniciar, pulsar el botón de bloqueo, usar /lock o tras un periodo de inactividad. Las llamadas continúan y los avisos ocultan su contenido. No cifra el disco. Si olvidas el PIN, cierra sesión desde la pantalla de bloqueo para eliminar el PIN y las cuentas guardadas; después vuelve a iniciar sesión."
        }
        "PauseInvitesForever" => "Recupera la opción de pausar invitaciones indefinidamente.",
        "PermissionsViewer" => {
            "Consulta los permisos de un usuario o canal y los roles de un servidor."
        }
        "PetPet" => "Añade el comando /petpet para crear GIF de caricias a partir de imágenes.",
        "PictureInPicture" => {
            "Añade el modo imagen en imagen a los vídeos junto al botón Descargar."
        }
        "PinDMs" => {
            "Fija conversaciones privadas al principio de la lista. Usa el clic derecho para fijarlas, quitarlas o reordenarlas."
        }
        "PingNotifications" => "Notificaciones personalizables con formato mejorado de menciones.",
        "PinIcon" => "Añade una chincheta a los mensajes fijados.",
        "PlainFolderIcon" => "Oculta los iconos pequeños de servidores en carpetas cerradas.",
        "PlatformIndicators" => {
            "Muestra indicadores de plataforma de usuarios, como escritorio, móvil o web."
        }
        "PolishWording" => "Mejora la redacción y la gramática de tus mensajes.",
        "PreviewMessage" => "Permite previsualizar mensajes antes de enviarlos.",
        "ProfileSets" => "Guarda y carga configuraciones locales de perfil desde el editor.",
        "Questify" => {
            "Mejora funciones concretas de Misiones, desactiva avisos molestos o permite ocultar Misiones por completo."
        }
        "QuickMention" => "Añade un botón de mención rápida a la barra de acciones de mensajes.",
        "QuickReply" => {
            "Responde con Ctrl + flecha arriba o abajo y edita con Ctrl + Mayús + flecha arriba o abajo."
        }
        "QuickThemeSwitcher" => "Cambia entre temas incluidos y personalizados mediante atajos.",
        "Quoter" => "Crea una imagen de cita inspiradora a partir de un mensaje.",
        "RandomVoice" => {
            "Añade un botón y un atajo para entrar en un canal de voz aleatorio que cumpla tus filtros."
        }
        "ReactionTimestamps" => "Muestra la hora de cada reacción en su ventana emergente.",
        "ReadAllNotificationsButton" => {
            "Marca como leídas todas las notificaciones de servidores con un clic."
        }
        "RecentDMSwitcher" => {
            "Cambia entre conversaciones recientes con Ctrl + Tab. Usa Ctrl + Mayús + Tab para retroceder."
        }
        "RelationshipNotifier" => "Avisa cuando un amigo, grupo o servidor te elimina.",
        "RemixRevived" => "Recupera el botón Remix para editar y enviar imágenes.",
        "RepeatMessages" => {
            "Repite mensajes rápidamente. Mayús + clic permite repetirlos como respuesta."
        }
        "ReplaceGoogleSearch" => "Sustituye la acción de buscar en Google por otros buscadores.",
        "ReplyPingControl" => {
            "Controla las menciones al responder, con listas de permitidos y bloqueados."
        }
        "ReplyTimestamp" => {
            "Muestra la hora del mensaje original en las vistas previas de respuestas."
        }
        "RevealAllSpoilers" => {
            "Ctrl + clic revela todos los spoilers del mensaje. Ctrl + Mayús + clic los revela en el canal."
        }
        "ReverseImageSearch" => "Añade la búsqueda inversa al menú contextual de imágenes.",
        "ReviewDB" => "Permite publicar reseñas de usuarios desde sus perfiles.",
        "RichMagnetLinks" => "Representa enlaces magnet como enlaces a mensajes.",
        "RichPresence" => {
            "Centro unificado de actividad para AudioBookShelf, osu!, stats.fm, Jellyfin, Plex, Navidrome y Gensokyo Radio."
        }
        "RoleColorEverywhere" => "Aplica el color del rol superior donde sea posible.",
        "RPCEditor" => "Edita el tipo y contenido de una actividad Rich Presence.",
        "SaveFavoriteGIFs" => "Exporta los enlaces de GIF favoritos.",
        "ScheduledMessages" => "Programa mensajes para una hora concreta o tras un intervalo.",
        "ScreenRecorder" => {
            "Añade una opción para grabar la pantalla y subir la grabación al canal."
        }
        "SearchFix" => "Corrige el error de búsqueda de la lupa.",
        "SecretRingToneEnabler" => {
            "Reproduce siempre la versión secreta del tono de llamada salvo durante eventos especiales."
        }
        "SedEnhanced" => "Amplía la función básica de sustitución de texto mediante sed.",
        "SekaiStickers" => "Integra los stickers de Sekai de TheOriginalAyaka.",
        "SendTimestamps" => {
            "Facilita el envío de fechas y horas mediante un botón del chat y atajos de texto. Consulta la descripción ampliada."
        }
        "ServerInfo" => "Permite consultar información de un servidor.",
        "ServerListIndicators" => {
            "Añade el número de amigos conectados o de servidores a la lista."
        }
        "ServerSearch" => {
            "Facilita la navegación entre servidores con un botón de búsqueda rápida."
        }
        "ShikiCodeblocks" => {
            "Añade temas de color de TextMate y VS Code y encabezados de lenguaje a bloques de código."
        }
        "ShowAllMessageButtons" => {
            "Muestra todos los botones de mensajes sin necesidad de mantener pulsada Mayús."
        }
        "ShowBadgesInChat" => "Muestra los distintivos del autor junto a su nombre en el chat.",
        "ShowConnections" => {
            "Muestra cuentas vinculadas en perfiles emergentes y en la barra lateral de conversaciones."
        }
        "ShowHiddenThings" => {
            "Muestra distintos elementos ocultos o exclusivos de moderadores independientemente de los permisos."
        }
        "ShowMessageEmbeds" => {
            "Añade una opción contextual para mostrar contenido integrado de enlaces que no lo tienen."
        }
        "ShowMeYourName" => {
            "Personaliza la combinación de apodos, nombres visibles y nombres de usuario mostrada en el chat."
        }
        "ShowRolesInChat" => {
            "Muestra el rol más alto del usuario junto a su nombre. Configura roles mediante clic derecho."
        }
        "ShowSongName" => {
            "Muestra el nombre de la canción en lugar del artista en la actividad de Spotify."
        }
        "ShowTimeoutDuration" => {
            "Muestra cuánto tiempo queda de una suspensión junto al icono o en su ayuda emergente."
        }
        "SidebarChat" => {
            "Abre un canal o conversación privada en un panel lateral secundario o una ventana emergente."
        }
        "Signature" => "Añade automáticamente una firma al final de tus mensajes.",
        "SilenceUsers" => {
            "Silencia las menciones y los contadores de servidor de usuarios concretos."
        }
        "SilentMessageToggle" => {
            "Añade un botón al chat para alternar el envío silencioso de mensajes."
        }
        "SilentTyping" => "Oculta que estás escribiendo.",
        "Snowfall" => "Añade partículas de nieve sobre la ventana del cliente.",
        "SongLink" => "Muestra enlaces a otras plataformas musicales mediante song.link.",
        "SongSpotlight" => "Destaca canciones en tu perfil.",
        "SortFriends" => "Ordena las solicitudes de amistad por fecha de recepción.",
        "SplitLargeMessages" => {
            "Divide mensajes demasiado largos en fragmentos compatibles con Discord antes de enviarlos."
        }
        "SpotifyCrack" => {
            "Permite escuchar juntos sin pausa automática en llamadas y continuar la actividad musical estando ausente."
        }
        "SpotifyShareCommands" => {
            "Comparte tu canción, álbum o artista actual de Spotify mediante /track, /album o /artist."
        }
        "StartupTimings" => {
            "Muestra los tiempos de las fases de arranque del cliente en los ajustes del plugin."
        }
        "StatusPresets" => "Guarda estados personalizados para volver a utilizarlos.",
        "StatusWhileActive" => {
            "Actualiza tu estado automáticamente cuando estás en un canal de voz."
        }
        "SteamStatusSync" => {
            "Sincroniza los estados conectado, ausente, invisible o desconectado con Steam."
        }
        "StickerBlocker" => "Permite impedir que se muestren determinados stickers.",
        "StickerPaste" => {
            "Inserta el sticker elegido en el cuadro de escritura sin enviarlo inmediatamente."
        }
        "Streaks" => {
            "Muestra una racha junto a usuarios con los que intercambias mensajes privados en días consecutivos."
        }
        "StreamerModeOn" => "Activa el modo streamer al comenzar a retransmitir en Discord.",
        "StreamingCodecDisabler" => {
            "Permite desactivar códecs de vídeo concretos en cámaras y retransmisiones."
        }
        "SuperReactionTweaks" => {
            "Configura cuántas superreacciones se reproducen simultáneamente y si se usan por defecto."
        }
        "TalkInReverse" => {
            "Invierte el contenido de los mensajes cuando se activa desde la barra del chat."
        }
        "TenorGifSearch" => "Permite usar Tenor o Giphy como buscador de GIF en lugar de Klipy.",
        "TextReplace" => {
            "Sustituye texto en tus mensajes. Encontrarás reglas preparadas en #textreplace-rules del servidor de Vencord."
        }
        "TidalEmbeds" => "Integra canciones de TIDAL para reproducirlas en Discord.",
        "Timezones" => "Muestra la hora local de los usuarios en perfiles y cabeceras de mensajes.",
        "Title" => "Sustituye el prefijo del título de la ventana.",
        "ToastNotifications" => {
            "Muestra avisos emergentes configurables para conversaciones privadas, grupos, amigos y canales de servidores."
        }
        "ToggleVideoBind" => "Añade un atajo personalizable para encender o apagar la cámara.",
        "ToneIndicators" => {
            "Muestra ayudas para indicadores de tono como /srs o /gen en los mensajes."
        }
        "Translate" => "Traduce mensajes con Google Translate, DeepL o Kagi.",
        "Translate+" => {
            "Plugin de traducción de Vencord compatible también con lenguajes artísticos."
        }
        "TypingIndicator" => "Indica si alguien está escribiendo en un canal.",
        "TypingTweaks" => "Muestra avatares y colores de rol en el indicador de escritura.",
        "Unindent" => "Elimina la sangría inicial de bloques de código.",
        "UnitConverter" => "Convierte unidades métricas a imperiales y viceversa.",
        "UniversalMention" => {
            "Permite autocompletar menciones a cualquier usuario independientemente de su acceso al canal."
        }
        "UnlimitedAccounts" => "Permite guardar más de cinco cuentas en el selector.",
        "UnlockedAvatarZoom" => {
            "Permite ampliar más las imágenes en el editor de recorte de avatares."
        }
        "UnreadCountBadge" => {
            "Muestra distintivos con el número de mensajes no leídos en la lista de canales."
        }
        "UnsuppressEmbeds" => {
            "Añade una opción al menú contextual para ocultar o volver a mostrar contenido integrado."
        }
        "UrlHighlighter" => "Resalta enlaces que coinciden con tus patrones.",
        "UserMessagesPronouns" => "Añade pronombres a los mensajes de usuarios.",
        "UserPFP" => {
            "Permite configurar avatares locales estáticos o animados para ti y otros usuarios."
        }
        "UserVoiceShow" => "Muestra un indicador cuando un usuario está en un canal de voz.",
        "USRBG" => "Muestra banners de usuarios de USRBG, incluso sin Nitro.",
        "ValidReply" => {
            "Corrige el error de que no se pudo cargar un mensaje al pasar el ratón por una respuesta."
        }
        "ValidUser" => {
            "Corrige las menciones de usuarios desconocidos al pasar el ratón sobre ellas."
        }
        "VcNarrator" => {
            "Anuncia mediante síntesis de voz entradas, salidas, cambios de canal y silenciamiento de micrófono o audio."
        }
        "VCPanelSettings" => "Controla ajustes de voz desde el panel de llamada.",
        "ViewIcons" => {
            "Hace pulsables avatares y banners de perfiles y añade opciones para ver iconos, banners y decoraciones."
        }
        "ViewRaw" => {
            "Copia y muestra el contenido o los datos sin procesar de mensajes, canales y servidores."
        }
        "VoiceButtons" => {
            "Envía mensajes privados o silencia el micrófono o audio de usuarios desde el panel de llamada."
        }
        "VoiceChannelLog" => {
            "Registra actividad de voz, entradas, salidas, sonidos, silenciamiento, cámara y pantalla compartida."
        }
        "VoiceChatDoubleClick" => "Entra en chats de voz mediante doble clic.",
        "VoiceChatUtilities" => {
            "Permite realizar varias acciones de voz en un canal completo, como mover, silenciar o desconectar."
        }
        "VoiceDownload" => {
            "Añade una opción para descargar mensajes de voz en otra pestaña del navegador."
        }
        "VoiceJoinMessages" => {
            "Muestra mensajes temporales locales cuando tus amigos entran en canales de voz."
        }
        "VoiceMessages" => {
            "Permite enviar mensajes de voz como en móvil mediante clic derecho en el botón de adjuntar."
        }
        "VoiceMessagesInBackground" => {
            "Mantiene los mensajes de voz reproduciéndose entre chats con un minirreproductor sincronizado."
        }
        "VoiceMessageTranscriber" => "Transcribe mensajes de voz localmente mediante Whisper.",
        "VoiceRejoin" => {
            "Vuelve a entrar automáticamente en una llamada privada o de servidor al reiniciar."
        }
        "VoiceStats" => "Muestra el tiempo que has pasado en voz con cada usuario en su perfil.",
        "VolumeBooster" => {
            "Permite superar el límite predeterminado de volumen de usuarios y retransmisiones."
        }
        "WaitForSlot" => {
            "Entra automáticamente en un canal de voz lleno cuando queda una plaza libre."
        }
        "WhitelistedEmojis" => {
            "Permite desactivar todos los emojis de mensajes salvo los de una lista de permitidos."
        }
        "WhoReacted" => "Muestra los avatares de los usuarios que reaccionaron a un mensaje.",
        "WhosWatching" => {
            "Pasa el ratón por el icono de pantalla compartida para ver quién está viendo tu retransmisión."
        }
        "WigglyText" => "Añade formato Markdown de texto ondulado.",
        "WriteUpperCase" => {
            "Escribe en mayúscula la primera letra de cada frase en el cuadro de escritura."
        }
        "XSOverlay" => "Reenvía notificaciones de Discord a XSOverlay en realidad virtual.",
        "ZipPreview" => "Previsualiza el contenido de archivos ZIP adjuntos.",
        _ => return None,
    })
}

pub(crate) fn text(source: &str) -> &str {
    if spanish(dc_intl::locale()) {
        spanish_text(source)
    } else {
        source
    }
}

fn spanish_text(source: &str) -> &str {
    match source {
        "Show All" => "Mostrar todos",
        "Show Favorites" => "Mostrar favoritos",
        "Show Enabled" => "Mostrar activados",
        "Show Disabled" => "Mostrar desactivados",
        "Show New" => "Mostrar nuevos",
        "Show Vencord" => "Mostrar Vencord",
        "Show Equicord" => "Mostrar Equicord",
        "Search plugins" => "Buscar plugins",
        "Filter by Tags" => "Filtrar por etiquetas",
        "Enable plugins" => "Activar plugins",
        "Off turns every plugin off at once. Each plugin keeps its own switch for when this is on again." => {
            "Al desactivar esta opción, se desactivan todos los plugins. Cada uno conserva su ajuste individual."
        }
        "Backup & Restore" => "Copia de seguridad y restauración",
        "Import or export your plugin settings." => "Importa o exporta los ajustes de tus plugins.",
        "Clear" => "Limpiar",
        "No plugins meet the search criteria." => "Ningún plugin coincide con la búsqueda.",
        "No tags match." => "No hay etiquetas que coincidan.",
        "Not running, all plugins are off" => "Inactivo: todos los plugins están desactivados",
        "NEW" => "NUEVO",
        "Made for gravecord" => "Creado para Gravecord",
        "Import" => "Importar",
        "Export" => "Exportar",
        "Import a backup" => "Importar una copia de seguridad",
        "Export plugin settings" => "Exportar ajustes de plugins",
        "Saves which plugins are on and their settings to a file that can be imported here again." => {
            "Guarda los plugins activos y sus ajustes en un archivo que puedes volver a importar."
        }
        "The file could not be saved." => "No se ha podido guardar el archivo.",
        "Enabled" => "Activado",
        "Disabled" => "Desactivado",
        "Ignore Bots" => "Ignorar bots",
        "Volume" => "Volumen",
        "Name" => "Nombre",
        "Users" => "Usuarios",
        "Find" => "Buscar",
        "Member List" => "Lista de miembros",
        "Blocked Words" => "Palabras bloqueadas",
        "Ignored Channels" => "Canales ignorados",
        "Show Indicator" => "Mostrar indicador",
        "Show Icon" => "Mostrar icono",
        "Ignore Self" => "Ignorarte a ti mismo",
        "Messages" => "Mensajes",
        "Activity Type" => "Tipo de actividad",
        "State" => "Estado",
        "Large Image" => "Imagen grande",
        "Large Image Text" => "Texto de imagen grande",
        "Small Image" => "Imagen pequeña",
        "Small Image Text" => "Texto de imagen pequeña",
        "Tag" => "Etiqueta",
        "Show in messages" => "Mostrar en mensajes",
        "Scope" => "Ámbito",
        "Speed" => "Velocidad",
        "Status To Set" => "Estado que establecer",
        "Notification Sound" => "Sonido de notificación",
        "Format" => "Formato",
        "Hide Blocked Users" => "Ocultar usuarios bloqueados",
        "Click Method" => "Método de clic",
        "Temporary Membership" => "Membresía temporal",
        "Keybind" => "Atajo de teclado",
        "Require Ctrl" => "Requerir Ctrl",
        "Require Shift" => "Requerir Mayús",
        "Require Alt" => "Requerir Alt",
        "Tags" => "Etiquetas",
        "Sort Order" => "Orden",
        "Embed" => "Contenido integrado",
        "Custom Engine URL" => "URL del buscador personalizado",
        "List Mode" => "Modo de lista",
        "Auto Mute" => "Silenciar micrófono automáticamente",
        "Auto Deafen" => "Desactivar audio automáticamente",
        "Show Milliseconds" => "Mostrar milisegundos",
        "Display Style" => "Estilo de visualización",
        "Ignore Users" => "Ignorar usuarios",
        "Voice Channels" => "Canales de voz",
        "Friends" => "Amigos",
        "Mentions" => "Menciones",
        "Direct Messages" => "Mensajes privados",
        "Show Notifications" => "Mostrar notificaciones",
        "Ignore Blocked Users" => "Ignorar usuarios bloqueados",
        "Service Key" => "Clave del servicio",
        "Open in App" => "Abrir en la aplicación",
        "App ID or Name" => "ID o nombre de aplicación",
        "Details" => "Detalles",
        "Stream URL" => "URL de retransmisión",
        "Disable Assets" => "Desactivar imágenes",
        "Disable Timestamps" => "Desactivar marcas de tiempo",
        "Tag Text" => "Texto de etiqueta",
        "Show in member list and profiles" => "Mostrar en la lista de miembros y perfiles",
        "Reason" => "Motivo",
        "Auto-delete Duration" => "Duración de borrado automático",
        "Pattern" => "Patrón",
        "Color" => "Color",
        "Replace" => "Sustituir",
        "Only if includes" => "Solo si contiene",
        "Quest or Reward Type" => "Tipo de misión o recompensa",
        "Included" => "Incluido",
        "Quest Task Type" => "Tipo de tarea de misión",
        "Auto-complete" => "Completar automáticamente",
        "Prioritize Server Profile" => "Priorizar perfil del servidor",
        "Icons" => "Iconos",
        "Status emojis" => "Emojis de estado",
        "Server banners" => "Banners de servidor",
        "Nameplates" => "Placas de nombre",
        "Role gradients" => "Degradados de roles",
        "Trust every link" => "Confiar en todos los enlaces",
        "Trust every download" => "Confiar en todas las descargas",
        "No server name to delete" => "No pedir el nombre del servidor al eliminarlo",
        "Ask before deleting" => "Preguntar antes de eliminar",
        "Pitch" => "Tono",
        "Message Length Limit" => "Límite de longitud de mensaje",
        "Process Own Messages" => "Procesar mensajes propios",
        "Sound Quality" => "Calidad de sonido",
        "Anonymise by default" => "Anonimizar por defecto",
        "Spoiler files" => "Marcar archivos como spoiler",
        "Anonymising method" => "Método de anonimización",
        "Random characters length" => "Longitud de caracteres aleatorios",
        "Consistent filename" => "Nombre de archivo constante",
        "Date format" => "Formato de fecha",
        "Only When Unfocused" => "Solo sin el foco",
        "Extensions" => "Extensiones",
        "Animate Banners" => "Animar banners",
        "Prefer Nameplate" => "Priorizar placa de nombre",
        "Icon Size" => "Tamaño de icono",
        "Special First" => "Especiales primero",
        "Render Gifs" => "Mostrar GIF",
        "Remove Game Activity Status" => "Eliminar estado de actividad de juego",
        "User Popout" => "Perfil emergente",
        "Hide Tooltip" => "Ocultar ayuda emergente",
        "All Activities Style" => "Estilo de todas las actividades",
        "None" => "Ninguno",
        "Always" => "Siempre",
        "Never" => "Nunca",
        "Default" => "Predeterminado",
        "Automatic" => "Automático",
        "Manual" => "Manual",
        "All" => "Todos",
        "Mine" => "Míos",
        "Yes" => "Sí",
        "No" => "No",
        "On" => "Activado",
        "Off" => "Desactivado",
        "Small" => "Pequeño",
        "Medium" => "Mediano",
        "Large" => "Grande",
        "Left" => "Izquierda",
        "Right" => "Derecha",
        "Top" => "Arriba",
        "Bottom" => "Abajo",
        "Ascending" => "Ascendente",
        "Descending" => "Descendente",
        "Online" => "Conectado",
        "Idle" => "Ausente",
        "Do Not Disturb" => "No molestar",
        "Invisible" => "Invisible",
        "Offline" => "Desconectado",
        "SongLink platform key" => "Clave de plataforma de SongLink",
        "Show this streaming link" => "Mostrar este enlace de reproducción",
        "Prefer native app URI when available" => {
            "Priorizar la URI de la aplicación cuando esté disponible"
        }
        "Application ID, activity name, or * for any" => {
            "ID de aplicación, nombre de actividad o * para cualquiera"
        }
        "Apply this rule" => "Aplicar esta regla",
        "Override the activity type" => "Sustituir el tipo de actividad",
        "Replacement name (:name:, or null to clear)" => {
            "Nombre de sustitución (:name: o null para borrar)"
        }
        "Replacement details (:details:, or null to clear)" => {
            "Detalles de sustitución (:details: o null para borrar)"
        }
        "Replacement state (:state:, or null to clear)" => {
            "Estado de sustitución (:state: o null para borrar)"
        }
        "Large image URL or asset key" => "URL o clave de la imagen grande",
        "Tooltip text for the large image" => "Texto emergente de la imagen grande",
        "Small image URL or asset key" => "URL o clave de la imagen pequeña",
        "Tooltip text for the small image" => "Texto emergente de la imagen pequeña",
        "Streaming link when Activity Type is Streaming" => {
            "Enlace de retransmisión cuando el tipo de actividad es Retransmitiendo"
        }
        "Strip activity images" => "Eliminar imágenes de actividad",
        "Strip activity elapsed timestamps" => "Eliminar tiempos transcurridos de actividad",
        "Tag name used in &tag quick switcher searches." => {
            "Nombre de etiqueta utilizado en búsquedas rápidas con &tag."
        }
        "Comma-separated user IDs assigned to this tag." => {
            "ID de usuarios asignados a la etiqueta, separados por comas."
        }
        "Custom ban reason shown in the ban dialog." => {
            "Motivo personalizado que aparece en el diálogo de expulsión."
        }
        "Message history auto-delete duration when selecting this reason." => {
            "Periodo de historial que se eliminará al elegir este motivo."
        }
        "Glob pattern to match URLs (* and ? wildcards)." => {
            "Patrón glob para URL (comodines * y ?)."
        }
        "Hex highlight color (#RRGGBB)." => "Color hexadecimal de resaltado (#RRGGBB).",
        "An optional name to help you identify this rule." => {
            "Nombre opcional para identificar esta regla."
        }
        "The text to replace" => "El texto que se sustituirá",
        "The text to replace the found text with" => "El texto que sustituirá al encontrado",
        "Optionally, only apply this rule if the message includes this text." => {
            "Si lo deseas, aplica esta regla solo si el mensaje contiene este texto."
        }
        "The regex pattern" => "El patrón de expresión regular",
        "Task or reward type included in badge counts and alerts." => {
            "Tipo de tarea o recompensa incluido en contadores y avisos."
        }
        "Count and notify for Quests of this type." => "Contar y avisar de misiones de este tipo.",
        "Task type eligible for background auto-complete." => {
            "Tipo de tarea apto para completar en segundo plano."
        }
        "Allow auto-completing Quests of this task type." => {
            "Permitir completar automáticamente misiones de este tipo."
        }
        "24h Time" => "Formato de 24 horas",
        "Account Standing Button" => "Botón de estado de la cuenta",
        "Actions Before Wait" => "Acciones antes de esperar",
        "Add Chatbar Button" => "Añadir botón a la barra del chat",
        "Additional Quotes" => "Frases adicionales",
        "Additional Quotes Delimiter" => "Separador de frases adicionales",
        "All file types" => "Todos los tipos de archivo",
        "Allow Auto Mod Messages" => "Permitir mensajes de AutoMod",
        "Allow Chat Body Drop" => "Permitir arrastrar contenido al chat",
        "Allow Default Emojis" => "Permitir emojis predeterminados",
        "Allow Mouse Control" => "Permitir control con ratón",
        "Allow Outside Of Dms" => "Permitir fuera de mensajes privados",
        "Allow Server Emojis" => "Permitir emojis del servidor",
        "Allow auto-complete and automation settings" => {
            "Permitir ajustes de automatización y completado automático"
        }
        "Allowed File Types" => "Tipos de archivo permitidos",
        "Allowed Friend IDs" => "ID de amigos permitidos",
        "Also Hide Ignored Users" => "Ocultar también usuarios ignorados",
        "Alternative line" => "Línea alternativa",
        "Always Animate Effects" => "Animar siempre los efectos",
        "Always Enable In Active Voice Chat" => "Activar siempre en chats de voz activos",
        "Always Log Current Channel" => "Registrar siempre el canal actual",
        "Always Log Direct Messages" => "Registrar siempre mensajes privados",
        "Always Ping On Reply" => "Mencionar siempre al responder",
        "Always Show Username" => "Mostrar siempre nombre de usuario",
        "Always play the sound" => "Reproducir siempre el sonido",
        "Am I typing" => "Estoy escribiendo",
        "Amount Of Users" => "Número de usuarios",
        "Amount To Keep" => "Cantidad que conservar",
        "Animate Effects" => "Animar efectos",
        "Animation: Close Button" => "Animación: botón Cerrar",
        "Animation: Compact Expand" => "Animación: expandir vista compacta",
        "Animation: Drag & Drop" => "Animación: arrastrar y soltar",
        "Animation: Enter/Exit" => "Animación: entrada y salida",
        "Animation: Hover" => "Animación: al pasar el ratón",
        "Animation: Icon Pop" => "Animación: aparición de iconos",
        "Animation: Mention Glow" => "Animación: brillo de menciones",
        "Animation: Plus Button" => "Animación: botón Añadir",
        "Animation: Quests Active" => "Animación: misiones activas",
        "Animation: Resize Handle" => "Animación: control de tamaño",
        "Animation: Selected Background" => "Animación: fondo seleccionado",
        "Animation: Selected Border" => "Animación: borde seleccionado",
        "Animation: Selection" => "Animación: selección",
        "Animation: Tab Positioning" => "Animación: posición de pestañas",
        "Animation: Tab Shadows" => "Animación: sombras de pestañas",
        "Announcement Badge Color" => "Color del distintivo de anuncios",
        "Announcement Badge Label" => "Texto del distintivo de anuncios",
        "Announcement Thread Badge Color" => "Color del distintivo de hilo de anuncios",
        "Announcement Thread Badge Label" => "Texto del distintivo de hilo de anuncios",
        "Api Url" => "URL de API",
        "Application ID" => "ID de aplicación",
        "Application Name" => "Nombre de aplicación",
        "Apply Color Only In DMs" => "Aplicar color solo en mensajes privados",
        "Apply Color Only To Users Without Color" => "Aplicar color solo a usuarios sin color",
        "Apply On Code Blocks" => "Aplicar a bloques de código",
        "Apply Only To DMs" => "Aplicar solo a mensajes privados",
        "Ask Before Saving Cropped" => "Preguntar antes de guardar el recorte",
        "Asked Timezone" => "Zona horaria solicitada",
        "Attachment File Extensions" => "Extensiones de archivos adjuntos",
        "Attachment Size Limit In Megabytes" => "Límite de tamaño de adjuntos en MB",
        "AudioBookShelf Enabled" => "AudioBookShelf activado",
        "AudioBookShelf Server URL" => "URL del servidor de AudioBookShelf",
        "AudioBookShelf Token / Password" => "Token o contraseña de AudioBookShelf",
        "AudioBookShelf Username" => "Usuario de AudioBookShelf",
        "Audios" => "Audios",
        "Auto Camera" => "Cámara automática",
        "Auto Close Modal" => "Cerrar ventana automáticamente",
        "Auto Copy URL" => "Copiar URL automáticamente",
        "Auto Correct on Word Boundary" => "Autocorrección al terminar palabras",
        "Auto Disable" => "Desactivación automática",
        "Auto Fill Arguments" => "Rellenar argumentos automáticamente",
        "Auto Format" => "Formato automático",
        "Auto Join" => "Entrada automática",
        "Auto Navigate" => "Navegación automática",
        "Auto Refresh" => "Actualización automática",
        "Auto Restart Enabled" => "Reinicio automático activado",
        "Auto Send" => "Envío automático",
        "Auto Stream" => "Retransmisión automática",
        "Auto Translate" => "Traducción automática",
        "Auto Translate Sent Messages" => "Traducir automáticamente mensajes enviados",
        "Auto-Upload Pasted Files" => "Subir automáticamente archivos pegados",
        "Auto-complete Quest types" => "Tipos de misión para completar automáticamente",
        "Auto-complete eligible Quests" => "Completar automáticamente misiones aptas",
        "Auto-enroll eligible Quests" => "Inscribirse automáticamente en misiones aptas",
        "AutoMod Embeds" => "Contenido integrado de AutoMod",
        "Avatar Preview Size" => "Tamaño de vista previa del avatar",
        "Avatars" => "Avatares",
        "Avoid AFK" => "Evitar estado AFK",
        "Avoid Matching States" => "Evitar estados coincidentes",
        "Avoid Stages" => "Evitar escenarios",
        "Background Check" => "Comprobación en segundo plano",
        "Background Opacity" => "Opacidad del fondo",
        "Banner Format" => "Formato de banner",
        "Base URL" => "URL base",
        "Bits Per Pixel (%)" => "Bits por píxel (%)",
        "Blacklisted Ids" => "ID bloqueados",
        "Block Ads" => "Bloquear anuncios",
        "Block Side" => "Lado del bloque",
        "Blocked Reply Display" => "Visualización de respuestas bloqueadas",
        "Blocked Stickers" => "Stickers bloqueados",
        "Blocked users" => "Usuarios bloqueados",
        "Blur All Channels" => "Difuminar todos los canales",
        "Blur Amount" => "Intensidad del desenfoque",
        "Bold URLs" => "URL en negrita",
        "Bookmark Notification Dot" => "Punto de notificación de marcador",
        "Bot Discriminators" => "Discriminadores de bots",
        "Bot Notifications" => "Notificaciones de bots",
        "Both styles" => "Ambos estilos",
        "Bots" => "Bots",
        "Bronze Color" => "Color bronce",
        "Buddy" => "Compañero",
        "Built-in Highlighter Fallback" => "Usar resaltador integrado como alternativa",
        "Button Position" => "Posición del botón",
        "Button1 Text" => "Texto del botón 1",
        "Button1 URL" => "URL del botón 1",
        "Button2 Text" => "Texto del botón 2",
        "Button2 URL" => "URL del botón 2",
        "Cache Limit" => "Límite de caché",
        "Cache Messages From Servers" => "Guardar mensajes de servidores en caché",
        "Call Notifications" => "Notificaciones de llamadas",
        "Camera" => "Cámara",
        "Can Collapse DM Section" => "Permitir plegar conversaciones privadas",
        "Cap At 99+" => "Limitar a 99+",
        "Case Sensitive" => "Distinguir mayúsculas y minúsculas",
        "Category Badge Color" => "Color del distintivo de categoría",
        "Category Badge Label" => "Texto del distintivo de categoría",
        "Channel Color" => "Color del canal",
        "Channel Drop Output" => "Resultado al arrastrar canales",
        "Channel IDs" => "ID de canales",
        "Channel Limit Condition" => "Condición del límite del canal",
        "Channel Opening Position" => "Posición de apertura del canal",
        "Channel User Limit" => "Límite de usuarios del canal",
        "Channels" => "Canales",
        "Chat Context Menu" => "Menú contextual del chat",
        "Chat Icon" => "Icono del chat",
        "Chat Icon Left Click Action" => "Acción del clic izquierdo en el icono del chat",
        "Chat Icon Middle Click Action" => "Acción del clic central en el icono del chat",
        "Chat Icon Right Click Action" => "Acción del clic derecho en el icono del chat",
        "Chat Mentions" => "Menciones del chat",
        "Check Interval (Seconds)" => "Intervalo de comprobación (segundos)",
        "Check Interval (minutes)" => "Intervalo de comprobación (minutos)",
        "Claimed Quest subsort" => "Orden secundario de misiones canjeadas",
        "Claimed tile tint color" => "Color de tarjeta de misión canjeada",
        "Clear Logs On Restart" => "Limpiar registros al reiniciar",
        "Click Threshold" => "Umbral de clic",
        "Click timeout (ms)" => "Tiempo de espera del clic (ms)",
        "Clickable Links" => "Enlaces pulsables",
        "Clickable avatars" => "Avatares pulsables",
        "Close After Execute" => "Cerrar tras ejecutar",
        "Close All Folders" => "Cerrar todas las carpetas",
        "Close All Home Button" => "Botón de inicio para cerrar todo",
        "Close Others" => "Cerrar otros",
        "Close Server Folder" => "Cerrar carpeta de servidores",
        "Close Tab Keybind" => "Tecla para cerrar pestaña",
        "Close Tab Shortcut" => "Atajo para cerrar pestaña",
        "Collapse Channel List" => "Plegar lista de canales",
        "Collapse Chat Buttons" => "Plegar botones del chat",
        _ => source,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn all_registered_plugin_descriptions_have_spanish_text() {
        for def in super::super::registry::DEFS {
            assert!(spanish_description(def.id).is_some(), "Missing {}", def.id);
        }
    }

    #[test]
    fn locale_and_unknown_text() {
        assert!(spanish("es-ES"));
        assert!(!spanish("en-US"));
        assert_eq!(spanish_text("Enabled"), "Activado");
        assert_eq!(spanish_text("unknown setting"), "unknown setting");
    }
}
