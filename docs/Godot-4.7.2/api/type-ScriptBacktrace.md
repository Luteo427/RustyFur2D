# ScriptBacktrace

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/ScriptBacktrace.xml)

Захваченный обратный след определенного скриптового языка.

[ScriptBacktrace](type-ScriptBacktrace.md) содержит уже захваченную обратную трассировку определенного языка скрипта, например GDScript или C#, которые захватываются с помощью `Engine.capture_script_backtraces`.
См. `ProjectSettings.debug/settings/gdscript/always_track_call_stacks` и `ProjectSettings.debug/settings/gdscript/always_track_local_variables` для способов управления содержимым этого класса.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-9810bc7c3dd0dc"></a>

### `format(indent_all: int = 0, indent_frames: int = 4) → String`

[script_backtrace.cpp, строка 177](../source/core/65858e54c49971.html#f14)

Модификаторы `const`

Преобразует обратную трассировку в [String](type-String.md), где вся строка будет иметь отступ в `indent_all` пробелов, а отдельные кадры стека будут дополнительно иметь отступ в `indent_frames` пробелов.
**Примечание:** Вызов `Object.to_string` в [ScriptBacktrace](type-ScriptBacktrace.md) даст тот же вывод, что и вызов `format` со всеми параметрами, оставленными со значениями по умолчанию.

<a id="entry-05ed9caff5949e"></a>

### `get_frame_count() → int`

[script_backtrace.h, строка 69](../source/core/5eeb6eb080656b.html#f3)

Модификаторы `const`

Возвращает количество кадров стека в обратной трассировке.

<a id="entry-a7b67617509f99"></a>

### `get_frame_file(index: int) → String`

[script_backtrace.cpp, строка 119](../source/core/65858e54c49971.html#f4)

Модификаторы `const`

Возвращает имя файла места вызова, представленного стековым кадром по указанному индексу.

<a id="entry-1e70fcf767f848"></a>

### `get_frame_function(index: int) → String`

[script_backtrace.cpp, строка 114](../source/core/65858e54c49971.html#f3)

Модификаторы `const`

Возвращает имя функции, вызванной в кадре стека по указанному индексу.

<a id="entry-423c41d1548691"></a>

### `get_frame_line(index: int) → int`

[script_backtrace.cpp, строка 124](../source/core/65858e54c49971.html#f5)

Модификаторы `const`

Возвращает номер строки места вызова, представленного стековым кадром по указанному индексу.

<a id="entry-ace1f5b2fa502b"></a>

### `get_global_variable_count() → int`

[script_backtrace.h, строка 74](../source/core/5eeb6eb080656b.html#f4)

Модификаторы `const`

Возвращает количество глобальных переменных (например, автозагрузочных синглтонов) в обратной трассировке.
**Примечание:** Это будет ненулевым, только если параметр `include_variables` был `true` при захвате обратной трассировки с помощью `Engine.capture_script_backtraces`.

<a id="entry-aa317cbd1ff4fb"></a>

### `get_global_variable_name(variable_index: int) → String`

[script_backtrace.cpp, строка 129](../source/core/65858e54c49971.html#f6)

Модификаторы `const`

Возвращает имя глобальной переменной по указанному индексу.

<a id="entry-1a121245b38b3f"></a>

### `get_global_variable_value(variable_index: int) → Variant`

[script_backtrace.cpp, строка 134](../source/core/65858e54c49971.html#f7)

Модификаторы `const`

Возвращает значение глобальной переменной по указанному индексу.
**Предупреждение:** При обратной трассировке GDScript возвращаемый [Variant](type-Variant.md) будет фактическим значением переменной, включая любые ссылки на объекты. Это означает, что сохранение возвращаемого [Variant](type-Variant.md) предотвратит освобождение любого такого объекта, поэтому обычно рекомендуется этого не делать.

<a id="entry-55f182461c1d9e"></a>

### `get_language_name() → String`

[script_backtrace.h, строка 66](../source/core/5eeb6eb080656b.html#f1)

Модификаторы `const`

Возвращает название языка скрипта, с которого была получена эта трассировка.

<a id="entry-1959967c98e631"></a>

### `get_local_variable_count(frame_index: int) → int`

[script_backtrace.cpp, строка 139](../source/core/65858e54c49971.html#f8)

Модификаторы `const`

Возвращает количество локальных переменных в стековом кадре по указанному индексу.
**Примечание:** Это будет ненулевым, только если параметр `include_variables` был `true` при захвате обратной трассировки с помощью `Engine.capture_script_backtraces`.

<a id="entry-e03e65f333ab4a"></a>

### `get_local_variable_name(frame_index: int, variable_index: int) → String`

[script_backtrace.cpp, строка 144](../source/core/65858e54c49971.html#f9)

Модификаторы `const`

Возвращает имя локальной переменной с указанным `variable_index` в кадре стека с указанным `frame_index`.

<a id="entry-f8501818792b79"></a>

### `get_local_variable_value(frame_index: int, variable_index: int) → Variant`

[script_backtrace.cpp, строка 151](../source/core/65858e54c49971.html#f10)

Модификаторы `const`

Возвращает значение локальной переменной по указанному `variable_index` в стековом кадре по указанному `frame_index`.
**Предупреждение:** При использовании обратных трассировок GDScript возвращаемый [Variant](type-Variant.md) будет фактическим значением переменной, включая любые ссылки на объекты. Это означает, что сохранение возвращаемого [Variant](type-Variant.md) предотвратит освобождение любого такого объекта, поэтому обычно рекомендуется этого не делать.

<a id="entry-091a44130a681f"></a>

### `get_member_variable_count(frame_index: int) → int`

[script_backtrace.cpp, строка 158](../source/core/65858e54c49971.html#f11)

Модификаторы `const`

Возвращает количество переменных-членов в стековом фрейме по указанному индексу.
**Примечание:** Это будет ненулевым, только если параметр `include_variables` был `true` при захвате обратной трассировки с помощью `Engine.capture_script_backtraces`.

<a id="entry-6ed2bd9724b0dd"></a>

### `get_member_variable_name(frame_index: int, variable_index: int) → String`

[script_backtrace.cpp, строка 163](../source/core/65858e54c49971.html#f12)

Модификаторы `const`

Возвращает имя переменной-члена с указанным `variable_index` в кадре стека с указанным `frame_index`.

<a id="entry-6f1deec09e3f90"></a>

### `get_member_variable_value(frame_index: int, variable_index: int) → Variant`

[script_backtrace.cpp, строка 170](../source/core/65858e54c49971.html#f13)

Модификаторы `const`

Возвращает значение переменной-члена по указанному `variable_index` в стековом кадре по указанному `frame_index`.
**Предупреждение:** При обратной трассировке GDScript возвращаемый [Variant](type-Variant.md) будет фактическим значением переменной, включая любые ссылки на объекты. Это означает, что сохранение возвращаемого [Variant](type-Variant.md) предотвратит освобождение любого такого объекта, поэтому обычно рекомендуется этого не делать.

<a id="entry-f4f50df614f5fd"></a>

### `is_empty() → bool`

[script_backtrace.h, строка 68](../source/core/5eeb6eb080656b.html#f2)

Модификаторы `const`

Возвращает `true`, если обратная трассировка не имеет стековых кадров.

## Реализация в исходниках

- [core/object/script_backtrace.cpp](../source/core/65858e54c49971.html)
- [core/object/script_backtrace.h](../source/core/5eeb6eb080656b.html)
