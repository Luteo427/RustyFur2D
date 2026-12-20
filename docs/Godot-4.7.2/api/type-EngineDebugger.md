# EngineDebugger

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/EngineDebugger.xml)

Открывает доступ к внутреннему отладчику.

[EngineDebugger](type-EngineDebugger.md) управляет связью между редактором и запущенной игрой. Он активен в запущенной игре. Через него можно отправлять/получать сообщения. Он также управляет профайлерами.

core · Создание экземпляра через ClassDB доступно

## Методы

<a id="entry-523f4dd32e095b"></a>

### `clear_breakpoints() → void`

[core_bind.cpp, строка 2297](../source/core/4d5744a7510ae3.html#f281)

Очищает все точки останова.

<a id="entry-94b660f802acd4"></a>

### `debug(can_continue: bool = true, is_error_breakpoint: bool = false) → void`

[core_bind.cpp, строка 2226](../source/core/4d5744a7510ae3.html#f269)

Запускает отладочную паузу в выполнении скрипта, при необходимости указывая, может ли программа продолжать работу на основе `can_continue` и была ли пауза вызвана точкой останова.

<a id="entry-30a4bd5856048f"></a>

### `get_depth() → int`

[core_bind.cpp, строка 2272](../source/core/4d5744a7510ae3.html#f276)

Модификаторы `const`

Возвращает текущую глубину отладки.

**experimental** 

<a id="entry-4e5c1aaa088b83"></a>

### `get_lines_left() → int`

[core_bind.cpp, строка 2262](../source/core/4d5744a7510ae3.html#f274)

Модификаторы `const`

Возвращает количество оставшихся строк.

**experimental** 

<a id="entry-6ce699229b8f81"></a>

### `has_capture(name: StringName) → bool`

[engine_debugger.cpp, строка 96](../source/core/0d38a3ac035007.html#f9) · [core_bind.cpp, строка 2217](../source/core/4d5744a7510ae3.html#f267)

Возвращает `true`, если захват (capture) с указанным именем присутствует, в противном случае `false`.

<a id="entry-c34da36448d203"></a>

### `has_profiler(name: StringName) → bool`

[engine_debugger.cpp, строка 92](../source/core/0d38a3ac035007.html#f8) · [core_bind.cpp, строка 2189](../source/core/4d5744a7510ae3.html#f262)

Возвращает `true`, если профайлер с указанным именем присутствует, в противном случае `false`.

<a id="entry-447d359d97ccfc"></a>

### `insert_breakpoint(line: int, source: StringName) → void`

[core_bind.cpp, строка 2287](../source/core/4d5744a7510ae3.html#f279)

Вставляет новую точку останова с заданными `source` и `line`.

<a id="entry-72512ad9488722"></a>

### `is_active() → bool`

[engine_debugger.h, строка 106](../source/core/3a00b1d1162c6e.html#f5) · [core_bind.cpp, строка 2166](../source/core/4d5744a7510ae3.html#f258)

Возвращает `true`, если отладчик активен, в противном случае `false`.

<a id="entry-2d0172c316fcf5"></a>

### `is_breakpoint(line: int, source: StringName) → bool`

[core_bind.cpp, строка 2277](../source/core/4d5744a7510ae3.html#f277)

Модификаторы `const`

Возвращает `true`, если заданные `source` и `line` представляют существующую точку останова.

<a id="entry-a1ae58c460bd19"></a>

### `is_profiling(name: StringName) → bool`

[engine_debugger.cpp, строка 88](../source/core/0d38a3ac035007.html#f7) · [core_bind.cpp, строка 2185](../source/core/4d5744a7510ae3.html#f261)

Возвращает `true`, если профилировщик с указанным именем присутствует и активен, в противном случае `false`.

<a id="entry-7685c746d68126"></a>

### `is_skipping_breakpoints() → bool`

[core_bind.cpp, строка 2282](../source/core/4d5744a7510ae3.html#f278)

Модификаторы `const`

Возвращает `true`, если отладчик пропускает точки останова, в противном случае `false`.

<a id="entry-b4db54e05a544c"></a>

### `line_poll() → void`

[engine_debugger.h, строка 128](../source/core/3a00b1d1162c6e.html#f7) · [core_bind.cpp, строка 2252](../source/core/4d5744a7510ae3.html#f272)

Запускает цикл обработки событий отладчика. Цель этого метода — просто обрабатывать события время от времени, когда скрипт может быть слишком занят, чтобы можно было отловить ошибки, такие как бесконечные циклы.

<a id="entry-3a50aaeac573d6"></a>

### `profiler_add_frame_data(name: StringName, data: Array) → void`

[engine_debugger.cpp, строка 80](../source/core/0d38a3ac035007.html#f6) · [core_bind.cpp, строка 2193](../source/core/4d5744a7510ae3.html#f263)

Вызывает вызываемый объект `add` профилировщика с заданными `name` и `data`.

<a id="entry-74c17ba2c47c2c"></a>

### `profiler_enable(name: StringName, enable: bool, arguments: Array = []) → void`

[engine_debugger.cpp, строка 71](../source/core/0d38a3ac035007.html#f5) · [core_bind.cpp, строка 2197](../source/core/4d5744a7510ae3.html#f264)

Вызывает `toggle` вызываемый объект профилировщика с заданными `name` и `arguments`. Включает/отключает тот же профилировщик в зависимости от аргумента `enable`.

<a id="entry-6f47744d3d09fa"></a>

### `register_message_capture(name: StringName, callable: Callable) → void`

[engine_debugger.cpp, строка 56](../source/core/0d38a3ac035007.html#f2) · [core_bind.cpp, строка 2203](../source/core/4d5744a7510ae3.html#f265)

Регистрирует захват сообщения с заданным `name`. Если `name` равно "my_message", то сообщения, начинающиеся с "my_message:", будут вызываться с заданным вызываемым объектом.
Вызываемый объект должен принимать строку сообщения и массив данных в качестве аргумента. Вызываемый объект должен возвращать `true`, если сообщение распознано.
**Примечание:** Вызываемый объект получит сообщение с удаленным префиксом, в отличие от `EditorDebuggerPlugin._capture`. См. описание [EditorDebuggerPlugin](type-EditorDebuggerPlugin.md) для примера.

<a id="entry-99a7d80494727d"></a>

### `register_profiler(name: StringName, profiler: EngineProfiler) → void`

[engine_debugger.cpp, строка 41](../source/core/0d38a3ac035007.html#f0) · [core_bind.cpp, строка 2170](../source/core/4d5744a7510ae3.html#f259)

Регистрирует профилировщик с указанным `name`. Для получения дополнительной информации см. [EngineProfiler](type-EngineProfiler.md).

<a id="entry-2eccd9190a9efc"></a>

### `remove_breakpoint(line: int, source: StringName) → void`

[core_bind.cpp, строка 2292](../source/core/4d5744a7510ae3.html#f280)

Удаляет точку останова с заданными `source` и `line`.

<a id="entry-fe999b52c158e0"></a>

### `script_debug(language: ScriptLanguage, can_continue: bool = true, is_error_breakpoint: bool = false) → void`

[core_bind.cpp, строка 2231](../source/core/4d5744a7510ae3.html#f270)

Запускает отладочную паузу в выполнении скрипта, при необходимости указывая, может ли программа продолжать работу на основе `can_continue` и была ли пауза вызвана точкой останова.

<a id="entry-c4a44bd67e32cc"></a>

### `send_message(message: String, data: Array) → void`

[core_bind.cpp, строка 2221](../source/core/4d5744a7510ae3.html#f268)

Отправляет сообщение с заданным массивом `message` и `data`.

<a id="entry-869c5a07baeec2"></a>

### `set_depth(depth: int) → void`

[core_bind.cpp, строка 2267](../source/core/4d5744a7510ae3.html#f275)

Устанавливает текущую глубину отладки.

**experimental** 

<a id="entry-f3dfdb731f6d70"></a>

### `set_lines_left(lines: int) → void`

[core_bind.cpp, строка 2257](../source/core/4d5744a7510ae3.html#f273)

Устанавливает текущие оставшиеся строки отладки.

**experimental** 

<a id="entry-2cfdc39f503c83"></a>

### `unregister_message_capture(name: StringName) → void`

[engine_debugger.cpp, строка 61](../source/core/0d38a3ac035007.html#f3) · [core_bind.cpp, строка 2211](../source/core/4d5744a7510ae3.html#f266)

Отменяет регистрацию захвата сообщения с указанным `name`.

<a id="entry-3b5a8def87da80"></a>

### `unregister_profiler(name: StringName) → void`

[engine_debugger.cpp, строка 46](../source/core/0d38a3ac035007.html#f1) · [core_bind.cpp, строка 2179](../source/core/4d5744a7510ae3.html#f260)

Отменяет регистрацию профилировщика с указанным `name`.

## Реализация в исходниках

- [core/debugger/engine_debugger.cpp](../source/core/0d38a3ac035007.html)
- [core/debugger/engine_debugger.h](../source/core/3a00b1d1162c6e.html)
