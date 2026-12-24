use jni::bind_java_type;

bind_java_type! {
    pub(crate) Activity => android.app.Activity,
    type_map = {
        Intent => android.content.Intent,
        Window => android.view.Window,
        WindowManager => android.view.WindowManager,
    },
    methods {
        fn finish_and_remove_task(),
        fn get_system_service(name: JString) -> JObject,
        fn get_window() -> Window,
        fn get_window_manager() -> WindowManager,
        fn move_task_to_back(non_root: bool) -> bool,
        fn start_activity(intent: Intent),
    },
}

bind_java_type! {
    pub(crate) Intent => android.content.Intent,
    type_map = { Uri => android.net.Uri },
    constructors { fn new(action: JString, uri: Uri) },
}

bind_java_type! {
    pub(crate) Uri => android.net.Uri,
    methods { static fn parse(uri: JString) -> Uri },
}

bind_java_type! {
    pub(crate) WindowManager => android.view.WindowManager,
    type_map = { Display => android.view.Display },
    methods { fn get_default_display() -> Display },
}

bind_java_type! {
    pub(crate) Display => android.view.Display,
    methods { fn get_refresh_rate() -> jfloat },
}

bind_java_type! {
    pub(crate) Window => android.view.Window,
    type_map = { DecorView => android.view.View },
    methods { fn get_decor_view() -> DecorView },
}

bind_java_type! {
    pub(crate) DecorView => android.view.View,
    type_map = { WindowInsets => android.view.WindowInsets },
    methods { fn get_root_window_insets() -> WindowInsets },
}

bind_java_type! {
    pub(crate) WindowInsets => android.view.WindowInsets,
    type_map = { EdgeInsets => android.graphics.Insets },
    methods { fn get_insets(mask: jint) -> EdgeInsets },
}

bind_java_type! {
    pub(crate) InsetsType => "android.view.WindowInsets$Type",
    methods {
        static fn display_cutout() -> jint,
        static fn ime() -> jint,
        static fn system_bars() -> jint,
    },
}

bind_java_type! {
    pub(crate) EdgeInsets => android.graphics.Insets,
    fields {
        top: jint,
        right: jint,
        bottom: jint,
        left: jint,
    },
}

bind_java_type! {
    pub(crate) ClipboardManager => android.content.ClipboardManager,
    type_map = { ClipData => android.content.ClipData },
    methods {
        fn get_primary_clip() -> ClipData,
        fn set_primary_clip(clip: ClipData),
    },
}

bind_java_type! {
    pub(crate) ClipData => android.content.ClipData,
    type_map = { ClipItem => "android.content.ClipData$Item" },
    methods {
        fn get_item_at(index: jint) -> ClipItem,
        static fn new_plain_text(
            label: java.lang.CharSequence,
            text: java.lang.CharSequence,
        ) -> ClipData,
    },
}

bind_java_type! {
    pub(crate) ClipItem => "android.content.ClipData$Item",
    type_map = { CharSequence => java.lang.CharSequence },
    methods { fn coerce_to_text(context: android.content.Context) -> CharSequence },
}

bind_java_type! {
    pub(crate) CharSequence => java.lang.CharSequence,
    methods { fn to_string() -> JString },
}

bind_java_type! {
    pub(crate) ViewConfiguration => android.view.ViewConfiguration,
    methods { static fn get_long_press_timeout() -> jint },
}

bind_java_type! {
    pub(crate) Process => android.os.Process,
    methods {
        static fn kill_process(id: jint),
        static fn my_pid() -> jint,
    },
}

bind_java_type! {
    pub(crate) ClockStyle => android.text.format.DateFormat,
    type_map = { DateFormat => java.text.DateFormat },
    methods { static fn get_time_format(context: android.content.Context) -> DateFormat },
}

bind_java_type! {
    pub(crate) DateFormat => java.text.DateFormat,
    type_map = {
        Date => java.util.Date,
        TimeZone => java.util.TimeZone,
    },
    methods {
        fn format(date: Date) -> JString,
        fn set_time_zone(zone: TimeZone),
    },
}

bind_java_type! {
    pub(crate) Date => java.util.Date,
    constructors { fn new(millis: jlong) },
}

bind_java_type! {
    pub(crate) TimeZone => java.util.TimeZone,
    methods { static fn get_time_zone(id: JString) -> TimeZone },
}
