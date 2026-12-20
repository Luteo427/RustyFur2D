# ScriptLanguageExtension

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [ScriptLanguage](type-ScriptLanguage.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/ScriptLanguageExtension.xml)

core · Создание экземпляра через ClassDB доступно

## Методы

<a id="entry-f884d4e01af4b9"></a>

### `_add_global_constant(name: StringName, value: Variant) → void`

Модификаторы `virtual required`

Виртуальная точка входа для реализации интерфейса ScriptLanguage. При запросе операции `add_global_constant` движок передаёт реализации перечисленные аргументы и использует результат указанного типа.

<a id="entry-b6fad8cf0e0456"></a>

### `_add_named_global_constant(name: StringName, value: Variant) → void`

Модификаторы `virtual required`

Виртуальная точка входа для реализации интерфейса ScriptLanguage. При запросе операции `add_named_global_constant` движок передаёт реализации перечисленные аргументы и использует результат указанного типа.

<a id="entry-6c8581da54d0fc"></a>

### `_auto_indent_code(code: String, from_line: int, to_line: int) → String`

Модификаторы `virtual required const`

Виртуальная точка входа для реализации интерфейса ScriptLanguage. При запросе операции `auto_indent_code` движок передаёт реализации перечисленные аргументы и использует результат указанного типа.

<a id="entry-72d1e586dec79a"></a>

### `_can_inherit_from_file() → bool`

Модификаторы `virtual required const`

Виртуальная точка входа для реализации интерфейса ScriptLanguage. При запросе операции `can_inherit_from_file` движок передаёт реализации перечисленные аргументы и использует результат указанного типа.

<a id="entry-eb274611e36cc6"></a>

### `_can_make_function() → bool`

Модификаторы `virtual required const`

Виртуальная точка входа для реализации интерфейса ScriptLanguage. При запросе операции `can_make_function` движок передаёт реализации перечисленные аргументы и использует результат указанного типа.

<a id="entry-f4efdfee7469c4"></a>

### `_complete_code(code: String, path: String, owner: Object) → Dictionary`

Модификаторы `virtual required const`

Виртуальная точка входа для реализации интерфейса ScriptLanguage. При запросе операции `complete_code` движок передаёт реализации перечисленные аргументы и использует результат указанного типа.

<a id="entry-c6e56156152cfe"></a>

### `_create_script() → Object`

Модификаторы `virtual const`

Виртуальная точка входа для реализации интерфейса ScriptLanguage. При запросе операции `create_script` движок передаёт реализации перечисленные аргументы и использует результат указанного типа.

**deprecated** Этот метод не вызывается движком.

<a id="entry-8bd18ae2a63e2c"></a>

### `_debug_get_current_stack_info() → Dictionary[]`

Модификаторы `virtual required`

Виртуальная точка входа для реализации интерфейса ScriptLanguage. При запросе операции `debug_get_current_stack_info` движок передаёт реализации перечисленные аргументы и использует результат указанного типа.

<a id="entry-2bc973f138da54"></a>

### `_debug_get_error() → String`

Модификаторы `virtual required const`

Виртуальная точка входа для реализации интерфейса ScriptLanguage. При запросе операции `debug_get_error` движок передаёт реализации перечисленные аргументы и использует результат указанного типа.

<a id="entry-33112bf21b6c89"></a>

### `_debug_get_globals(max_subitems: int, max_depth: int) → Dictionary`

Модификаторы `virtual required`

Виртуальная точка входа для реализации интерфейса ScriptLanguage. При запросе операции `debug_get_globals` движок передаёт реализации перечисленные аргументы и использует результат указанного типа.

<a id="entry-cea74dcd798b0e"></a>

### `_debug_get_stack_level_count() → int`

Модификаторы `virtual required const`

Виртуальная точка входа для реализации интерфейса ScriptLanguage. При запросе операции `debug_get_stack_level_count` движок передаёт реализации перечисленные аргументы и использует результат указанного типа.

<a id="entry-129d1d687dfa08"></a>

### `_debug_get_stack_level_function(level: int) → String`

Модификаторы `virtual required const`

Виртуальная точка входа для реализации интерфейса ScriptLanguage. При запросе операции `debug_get_stack_level_function` движок передаёт реализации перечисленные аргументы и использует результат указанного типа.

<a id="entry-64732e682c3024"></a>

### `_debug_get_stack_level_instance(level: int) → void*`

Модификаторы `virtual required`

Виртуальная точка входа для реализации интерфейса ScriptLanguage. При запросе операции `debug_get_stack_level_instance` движок передаёт реализации перечисленные аргументы и использует результат указанного типа.

<a id="entry-35ef50da7aa82b"></a>

### `_debug_get_stack_level_line(level: int) → int`

Модификаторы `virtual required const`

Виртуальная точка входа для реализации интерфейса ScriptLanguage. При запросе операции `debug_get_stack_level_line` движок передаёт реализации перечисленные аргументы и использует результат указанного типа.

<a id="entry-7306f17e3c2e26"></a>

### `_debug_get_stack_level_locals(level: int, max_subitems: int, max_depth: int) → Dictionary`

Модификаторы `virtual required`

Виртуальная точка входа для реализации интерфейса ScriptLanguage. При запросе операции `debug_get_stack_level_locals` движок передаёт реализации перечисленные аргументы и использует результат указанного типа.

<a id="entry-8d177d910a5ab0"></a>

### `_debug_get_stack_level_members(level: int, max_subitems: int, max_depth: int) → Dictionary`

Модификаторы `virtual required`

Виртуальная точка входа для реализации интерфейса ScriptLanguage. При запросе операции `debug_get_stack_level_members` движок передаёт реализации перечисленные аргументы и использует результат указанного типа.

<a id="entry-ec423e8946297b"></a>

### `_debug_get_stack_level_source(level: int) → String`

Модификаторы `virtual required const`

Возвращает источник, связанный с заданной позицией стека отладки.

<a id="entry-7b8d0613a39483"></a>

### `_debug_parse_stack_level_expression(level: int, expression: String, max_subitems: int, max_depth: int) → String`

Модификаторы `virtual required`

Виртуальная точка входа для реализации интерфейса ScriptLanguage. При запросе операции `debug_parse_stack_level_expression` движок передаёт реализации перечисленные аргументы и использует результат указанного типа.

<a id="entry-c99eb0e3db3ed3"></a>

### `_find_function(function: String, code: String) → int`

Модификаторы `virtual required const`

Возвращает строку, в которой функция определена в коде, или `-1`, если функция отсутствует.

<a id="entry-4205500be53016"></a>

### `_finish() → void`

Модификаторы `virtual required`

Виртуальная точка входа для реализации интерфейса ScriptLanguage. При запросе операции `finish` движок передаёт реализации перечисленные аргументы и использует результат указанного типа.

<a id="entry-0c15eed4c689dc"></a>

### `_frame() → void`

Модификаторы `virtual required`

Виртуальная точка входа для реализации интерфейса ScriptLanguage. При запросе операции `frame` движок передаёт реализации перечисленные аргументы и использует результат указанного типа.

<a id="entry-0639d6fe92725b"></a>

### `_get_built_in_templates(object: StringName) → Dictionary[]`

Модификаторы `virtual required const`

Виртуальная точка входа для реализации интерфейса ScriptLanguage. При запросе операции `get_built_in_templates` движок передаёт реализации перечисленные аргументы и использует результат указанного типа.

<a id="entry-9d5a420c0a7340"></a>

### `_get_comment_delimiters() → PackedStringArray`

Модификаторы `virtual required const`

Виртуальная точка входа для реализации интерфейса ScriptLanguage. При запросе операции `get_comment_delimiters` движок передаёт реализации перечисленные аргументы и использует результат указанного типа.

<a id="entry-42a28fbf5c2695"></a>

### `_get_doc_comment_delimiters() → PackedStringArray`

Модификаторы `virtual const`

Виртуальная точка входа для реализации интерфейса ScriptLanguage. При запросе операции `get_doc_comment_delimiters` движок передаёт реализации перечисленные аргументы и использует результат указанного типа.

<a id="entry-d1e0131b212e4a"></a>

### `_get_extension() → String`

Модификаторы `virtual required const`

Виртуальная точка входа для реализации интерфейса ScriptLanguage. При запросе операции `get_extension` движок передаёт реализации перечисленные аргументы и использует результат указанного типа.

<a id="entry-dd13232625e1fe"></a>

### `_get_global_class_name(path: String) → Dictionary`

Модификаторы `virtual required const`

Виртуальная точка входа для реализации интерфейса ScriptLanguage. При запросе операции `get_global_class_name` движок передаёт реализации перечисленные аргументы и использует результат указанного типа.

<a id="entry-29fa2402099301"></a>

### `_get_name() → String`

Модификаторы `virtual required const`

Виртуальная точка входа для реализации интерфейса ScriptLanguage. При запросе операции `get_name` движок передаёт реализации перечисленные аргументы и использует результат указанного типа.

<a id="entry-7e1edf796e3bf6"></a>

### `_get_public_annotations() → Dictionary[]`

Модификаторы `virtual required const`

Виртуальная точка входа для реализации интерфейса ScriptLanguage. При запросе операции `get_public_annotations` движок передаёт реализации перечисленные аргументы и использует результат указанного типа.

<a id="entry-fb2aaa96d2600c"></a>

### `_get_public_constants() → Dictionary`

Модификаторы `virtual required const`

Виртуальная точка входа для реализации интерфейса ScriptLanguage. При запросе операции `get_public_constants` движок передаёт реализации перечисленные аргументы и использует результат указанного типа.

<a id="entry-d0d7b5b885e9e5"></a>

### `_get_public_functions() → Dictionary[]`

Модификаторы `virtual required const`

Виртуальная точка входа для реализации интерфейса ScriptLanguage. При запросе операции `get_public_functions` движок передаёт реализации перечисленные аргументы и использует результат указанного типа.

<a id="entry-2ae5f6297f2ece"></a>

### `_get_recognized_extensions() → PackedStringArray`

Модификаторы `virtual required const`

Виртуальная точка входа для реализации интерфейса ScriptLanguage. При запросе операции `get_recognized_extensions` движок передаёт реализации перечисленные аргументы и использует результат указанного типа.

<a id="entry-0de127ed78c060"></a>

### `_get_reserved_words() → PackedStringArray`

Модификаторы `virtual required const`

Виртуальная точка входа для реализации интерфейса ScriptLanguage. При запросе операции `get_reserved_words` движок передаёт реализации перечисленные аргументы и использует результат указанного типа.

<a id="entry-0303be746e733e"></a>

### `_get_string_delimiters() → PackedStringArray`

Модификаторы `virtual required const`

Виртуальная точка входа для реализации интерфейса ScriptLanguage. При запросе операции `get_string_delimiters` движок передаёт реализации перечисленные аргументы и использует результат указанного типа.

<a id="entry-c13bf895bd4e52"></a>

### `_get_type() → String`

Модификаторы `virtual required const`

Виртуальная точка входа для реализации интерфейса ScriptLanguage. При запросе операции `get_type` движок передаёт реализации перечисленные аргументы и использует результат указанного типа.

<a id="entry-2c9b4b835dd3df"></a>

### `_handles_global_class_type(type: String) → bool`

Модификаторы `virtual required const`

Виртуальная точка входа для реализации интерфейса ScriptLanguage. При запросе операции `handles_global_class_type` движок передаёт реализации перечисленные аргументы и использует результат указанного типа.

<a id="entry-5a6b6d3356e041"></a>

### `_has_named_classes() → bool`

Модификаторы `virtual const`

Виртуальная точка входа для реализации интерфейса ScriptLanguage. При запросе операции `has_named_classes` движок передаёт реализации перечисленные аргументы и использует результат указанного типа.

**deprecated** Этот метод не вызывается движком.

<a id="entry-6d2b635d49398d"></a>

### `_init() → void`

Модификаторы `virtual required`

Виртуальная точка входа для реализации интерфейса ScriptLanguage. При запросе операции `init` движок передаёт реализации перечисленные аргументы и использует результат указанного типа.

<a id="entry-bc0adcbcabb609"></a>

### `_is_control_flow_keyword(keyword: String) → bool`

Модификаторы `virtual required const`

Виртуальная точка входа для реализации интерфейса ScriptLanguage. При запросе операции `is_control_flow_keyword` движок передаёт реализации перечисленные аргументы и использует результат указанного типа.

<a id="entry-f8a11a060181c9"></a>

### `_is_using_templates() → bool`

Модификаторы `virtual required`

Виртуальная точка входа для реализации интерфейса ScriptLanguage. При запросе операции `is_using_templates` движок передаёт реализации перечисленные аргументы и использует результат указанного типа.

<a id="entry-44ebe4f0298949"></a>

### `_lookup_code(code: String, symbol: String, path: String, owner: Object) → Dictionary`

Модификаторы `virtual required const`

Виртуальная точка входа для реализации интерфейса ScriptLanguage. При запросе операции `lookup_code` движок передаёт реализации перечисленные аргументы и использует результат указанного типа.

<a id="entry-d38a2f75d12c07"></a>

### `_make_function(class_name: String, function_name: String, function_args: PackedStringArray) → String`

Модификаторы `virtual required const`

Виртуальная точка входа для реализации интерфейса ScriptLanguage. При запросе операции `make_function` движок передаёт реализации перечисленные аргументы и использует результат указанного типа.

<a id="entry-5a9baef21b5b71"></a>

### `_make_template(template: String, class_name: String, base_class_name: String) → Script`

Модификаторы `virtual required const`

Виртуальная точка входа для реализации интерфейса ScriptLanguage. При запросе операции `make_template` движок передаёт реализации перечисленные аргументы и использует результат указанного типа.

<a id="entry-c34641b4113eaf"></a>

### `_open_in_external_editor(script: Script, line: int, column: int) → int`

Модификаторы `virtual required`

Перечисление результата `Error`

Виртуальная точка входа для реализации интерфейса ScriptLanguage. При запросе операции `open_in_external_editor` движок передаёт реализации перечисленные аргументы и использует результат указанного типа.

<a id="entry-fdffb21496b910"></a>

### `_overrides_external_editor() → bool`

Модификаторы `virtual required`

Виртуальная точка входа для реализации интерфейса ScriptLanguage. При запросе операции `overrides_external_editor` движок передаёт реализации перечисленные аргументы и использует результат указанного типа.

<a id="entry-b6efdc23a8b542"></a>

### `_preferred_file_name_casing() → int`

Модификаторы `virtual const`

Перечисление результата `ScriptLanguage.ScriptNameCasing`

Виртуальная точка входа для реализации интерфейса ScriptLanguage. При запросе операции `preferred_file_name_casing` движок передаёт реализации перечисленные аргументы и использует результат указанного типа.

<a id="entry-fdbdc72d38e1a3"></a>

### `_profiling_get_accumulated_data(info_array: ScriptLanguageExtensionProfilingInfo*, info_max: int) → int`

Модификаторы `virtual required`

Виртуальная точка входа для реализации интерфейса ScriptLanguage. При запросе операции `profiling_get_accumulated_data` движок передаёт реализации перечисленные аргументы и использует результат указанного типа.

<a id="entry-572ae16cc20f1b"></a>

### `_profiling_get_frame_data(info_array: ScriptLanguageExtensionProfilingInfo*, info_max: int) → int`

Модификаторы `virtual required`

Виртуальная точка входа для реализации интерфейса ScriptLanguage. При запросе операции `profiling_get_frame_data` движок передаёт реализации перечисленные аргументы и использует результат указанного типа.

<a id="entry-3c05ab8c8b12bf"></a>

### `_profiling_set_save_native_calls(enable: bool) → void`

Модификаторы `virtual required`

Виртуальная точка входа для реализации интерфейса ScriptLanguage. При запросе операции `profiling_set_save_native_calls` движок передаёт реализации перечисленные аргументы и использует результат указанного типа.

<a id="entry-9aa1e52cd19183"></a>

### `_profiling_start() → void`

Модификаторы `virtual required`

Виртуальная точка входа для реализации интерфейса ScriptLanguage. При запросе операции `profiling_start` движок передаёт реализации перечисленные аргументы и использует результат указанного типа.

<a id="entry-811433b03e3401"></a>

### `_profiling_stop() → void`

Модификаторы `virtual required`

Виртуальная точка входа для реализации интерфейса ScriptLanguage. При запросе операции `profiling_stop` движок передаёт реализации перечисленные аргументы и использует результат указанного типа.

<a id="entry-0eb83083624ab7"></a>

### `_reload_all_scripts() → void`

Модификаторы `virtual required`

Виртуальная точка входа для реализации интерфейса ScriptLanguage. При запросе операции `reload_all_scripts` движок передаёт реализации перечисленные аргументы и использует результат указанного типа.

<a id="entry-7e69824fed9221"></a>

### `_reload_scripts(scripts: Array, soft_reload: bool) → void`

Модификаторы `virtual required`

Перезагружает все `scripts` с диска, и детали того, как это происходит, зависят от [ScriptLanguageExtension](type-ScriptLanguageExtension.md).

<a id="entry-65ecc0485dd1bc"></a>

### `_reload_tool_script(script: Script, soft_reload: bool) → void`

Модификаторы `virtual required`

Перезагружает указанный `script` с диска, и детали того, как это происходит, зависят от [ScriptLanguageExtension](type-ScriptLanguageExtension.md).

<a id="entry-15e9ac76f3dd5f"></a>

### `_remove_named_global_constant(name: StringName) → void`

Модификаторы `virtual required`

Виртуальная точка входа для реализации интерфейса ScriptLanguage. При запросе операции `remove_named_global_constant` движок передаёт реализации перечисленные аргументы и использует результат указанного типа.

<a id="entry-959454b0801943"></a>

### `_supports_builtin_mode() → bool`

Модификаторы `virtual required const`

Виртуальная точка входа для реализации интерфейса ScriptLanguage. При запросе операции `supports_builtin_mode` движок передаёт реализации перечисленные аргументы и использует результат указанного типа.

<a id="entry-3ead53b51b5794"></a>

### `_supports_documentation() → bool`

Модификаторы `virtual required const`

Виртуальная точка входа для реализации интерфейса ScriptLanguage. При запросе операции `supports_documentation` движок передаёт реализации перечисленные аргументы и использует результат указанного типа.

<a id="entry-10d4dbe7f2785b"></a>

### `_thread_enter() → void`

Модификаторы `virtual required`

Виртуальная точка входа для реализации интерфейса ScriptLanguage. При запросе операции `thread_enter` движок передаёт реализации перечисленные аргументы и использует результат указанного типа.

<a id="entry-ea106452012c45"></a>

### `_thread_exit() → void`

Модификаторы `virtual required`

Виртуальная точка входа для реализации интерфейса ScriptLanguage. При запросе операции `thread_exit` движок передаёт реализации перечисленные аргументы и использует результат указанного типа.

<a id="entry-ade8543edc1de6"></a>

### `_validate(script: String, path: String, validate_functions: bool, validate_errors: bool, validate_warnings: bool, validate_safe_lines: bool) → Dictionary`

Модификаторы `virtual required const`

Виртуальная точка входа для реализации интерфейса ScriptLanguage. При запросе операции `validate` движок передаёт реализации перечисленные аргументы и использует результат указанного типа.

<a id="entry-79f825547784d0"></a>

### `_validate_path(path: String) → String`

Модификаторы `virtual required const`

Виртуальная точка входа для реализации интерфейса ScriptLanguage. При запросе операции `validate_path` движок передаёт реализации перечисленные аргументы и использует результат указанного типа.

## Константы и перечисления

<a id="entry-08ba52f21afe16"></a>

### `LOOKUP_RESULT_SCRIPT_LOCATION`

Значение `0` · Перечисление `LookupResultType`

Категория SCRIPT_LOCATION в результате поиска символа языковой службой.

<a id="entry-8a06027a4ce427"></a>

### `LOOKUP_RESULT_CLASS`

Значение `1` · Перечисление `LookupResultType`

Категория CLASS в результате поиска символа языковой службой.

<a id="entry-5da8f13e25313d"></a>

### `LOOKUP_RESULT_CLASS_CONSTANT`

Значение `2` · Перечисление `LookupResultType`

Категория CLASS_CONSTANT в результате поиска символа языковой службой.

<a id="entry-76d2cb9e6ac378"></a>

### `LOOKUP_RESULT_CLASS_PROPERTY`

Значение `3` · Перечисление `LookupResultType`

Категория CLASS_PROPERTY в результате поиска символа языковой службой.

<a id="entry-ac1d2e56bc22b2"></a>

### `LOOKUP_RESULT_CLASS_METHOD`

Значение `4` · Перечисление `LookupResultType`

Категория CLASS_METHOD в результате поиска символа языковой службой.

<a id="entry-3bb8843b6504be"></a>

### `LOOKUP_RESULT_CLASS_SIGNAL`

Значение `5` · Перечисление `LookupResultType`

Категория CLASS_SIGNAL в результате поиска символа языковой службой.

<a id="entry-1c45a6c3280a38"></a>

### `LOOKUP_RESULT_CLASS_ENUM`

Значение `6` · Перечисление `LookupResultType`

Категория CLASS_ENUM в результате поиска символа языковой службой.

<a id="entry-3105a40571d49d"></a>

### `LOOKUP_RESULT_CLASS_TBD_GLOBALSCOPE`

Значение `7` · Перечисление `LookupResultType`

**deprecated** 

<a id="entry-b50f8f83dc3853"></a>

### `LOOKUP_RESULT_CLASS_ANNOTATION`

Значение `8` · Перечисление `LookupResultType`

Категория CLASS_ANNOTATION в результате поиска символа языковой службой.

<a id="entry-db3a54c796caec"></a>

### `LOOKUP_RESULT_LOCAL_CONSTANT`

Значение `9` · Перечисление `LookupResultType`

Категория LOCAL_CONSTANT в результате поиска символа языковой службой.

<a id="entry-34b7c666092709"></a>

### `LOOKUP_RESULT_LOCAL_VARIABLE`

Значение `10` · Перечисление `LookupResultType`

Категория LOCAL_VARIABLE в результате поиска символа языковой службой.

<a id="entry-b6d07ecbd22094"></a>

### `LOOKUP_RESULT_MAX`

Значение `11` · Перечисление `LookupResultType`

Верхняя граница перечисления, используемая при проверке или обходе значений.

<a id="entry-ce0b7f96d11558"></a>

### `LOCATION_LOCAL`

Значение `0` · Перечисление `CodeCompletionLocation`

Параметр является локальным по отношению к местоположению запроса на автодополнение кода - например, локальной переменной. Последующее значение местоположения представляет параметры из внешнего класса, точное значение представляет, насколько они далеки (с точки зрения внутренних классов).

<a id="entry-9cc6ae52b23d7a"></a>

### `LOCATION_PARENT_MASK`

Значение `256` · Перечисление `CodeCompletionLocation`

Опция из содержащего класса или родительского класса относительно расположения запроса на автодополнение кода. Выполните побитовое ИЛИ с глубиной класса (например, `0` для локального класса, `1` для родительского, `2` для прародительского и т. д.), чтобы сохранить глубину опции в классе или родительском классе.

<a id="entry-645dcdf418880d"></a>

### `LOCATION_OTHER_USER_CODE`

Значение `512` · Перечисление `CodeCompletionLocation`

Опция взята из пользовательского кода, который не является локальным и не находится в производном классе (например, Autoload Singletons).

<a id="entry-c9cfb40d1cbed7"></a>

### `LOCATION_OTHER`

Значение `1024` · Перечисление `CodeCompletionLocation`

Опция взята из другого кода движка, не охваченного другими константами перечисления, например, встроенными классами.

<a id="entry-832ecc971a0daa"></a>

### `CODE_COMPLETION_KIND_CLASS`

Значение `0` · Перечисление `CodeCompletionKind`

Категория CLASS для предложения автодополнения.

<a id="entry-1cec544c7079de"></a>

### `CODE_COMPLETION_KIND_FUNCTION`

Значение `1` · Перечисление `CodeCompletionKind`

Категория FUNCTION для предложения автодополнения.

<a id="entry-cf48553b7a734d"></a>

### `CODE_COMPLETION_KIND_SIGNAL`

Значение `2` · Перечисление `CodeCompletionKind`

Категория SIGNAL для предложения автодополнения.

<a id="entry-7a356fe45bd434"></a>

### `CODE_COMPLETION_KIND_VARIABLE`

Значение `3` · Перечисление `CodeCompletionKind`

Категория VARIABLE для предложения автодополнения.

<a id="entry-1cb845d9b6b499"></a>

### `CODE_COMPLETION_KIND_MEMBER`

Значение `4` · Перечисление `CodeCompletionKind`

Категория MEMBER для предложения автодополнения.

<a id="entry-ff2a4f9adff16f"></a>

### `CODE_COMPLETION_KIND_ENUM`

Значение `5` · Перечисление `CodeCompletionKind`

Категория ENUM для предложения автодополнения.

<a id="entry-009e4268435a52"></a>

### `CODE_COMPLETION_KIND_CONSTANT`

Значение `6` · Перечисление `CodeCompletionKind`

Категория CONSTANT для предложения автодополнения.

<a id="entry-9fffa8440f2f9c"></a>

### `CODE_COMPLETION_KIND_NODE_PATH`

Значение `7` · Перечисление `CodeCompletionKind`

Категория NODE_PATH для предложения автодополнения.

<a id="entry-f3d836d2bf7b1a"></a>

### `CODE_COMPLETION_KIND_FILE_PATH`

Значение `8` · Перечисление `CodeCompletionKind`

Категория FILE_PATH для предложения автодополнения.

<a id="entry-585eae3ee3126d"></a>

### `CODE_COMPLETION_KIND_PLAIN_TEXT`

Значение `9` · Перечисление `CodeCompletionKind`

Категория PLAIN_TEXT для предложения автодополнения.

<a id="entry-91b9f237d25cb6"></a>

### `CODE_COMPLETION_KIND_KEYWORD`

Значение `10` · Перечисление `CodeCompletionKind`

Категория KEYWORD для предложения автодополнения.

<a id="entry-25392b6610aaac"></a>

### `CODE_COMPLETION_KIND_MAX`

Значение `11` · Перечисление `CodeCompletionKind`

Верхняя граница перечисления, используемая при проверке или обходе значений.

## Реализация в исходниках

- [core/object/script_language_extension.cpp](../source/core/639ad4e286013c.html)
- [core/object/script_language_extension.h](../source/core/a74ec478ddbff4.html)
