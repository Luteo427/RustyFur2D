# EditorDebuggerSession

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/EditorDebuggerSession.xml)

Класс для взаимодействия с отладчиком редактора.

Этот класс нельзя создать напрямую, и его необходимо получить через [EditorDebuggerPlugin](type-EditorDebuggerPlugin.md).
Вы можете добавлять вкладки в пользовательский интерфейс сеанса с помощью `add_session_tab`, отправлять сообщения с помощью `send_message` и переключать [EngineProfiler](type-EngineProfiler.md) с помощью `toggle_profiler`.

editor · Создание экземпляра через ClassDB отключено · Объект со счётчиком ссылок

## Методы

<a id="entry-708127b1c7a74a"></a>

### `add_session_tab(control: Control) → void`

[editor_debugger_plugin.cpp, строка 69](../source/editor/73f2735a26796e.html#f4)

Добавляет заданный `control` в пользовательский интерфейс сеанса отладки на нижней панели отладчика. Имя узла `control` будет использоваться в качестве заголовка вкладки.

<a id="entry-72512ad9488722"></a>

### `is_active() → bool`

[editor_debugger_plugin.cpp, строка 101](../source/editor/73f2735a26796e.html#f10)

Возвращает `true`, если сеанс отладки в данный момент подключен к удаленному экземпляру.

<a id="entry-e944ca5a59d194"></a>

### `is_breaked() → bool`

[editor_debugger_plugin.cpp, строка 91](../source/editor/73f2735a26796e.html#f8)

Возвращает `true`, если присоединенный удаленный экземпляр в данный момент находится в цикле отладки.

<a id="entry-8b15f8635567e9"></a>

### `is_debuggable() → bool`

[editor_debugger_plugin.cpp, строка 96](../source/editor/73f2735a26796e.html#f9)

Возвращает `true`, если присоединенный удаленный экземпляр может быть отлажен.

<a id="entry-e2b1442b98b4f5"></a>

### `remove_session_tab(control: Control) → void`

[editor_debugger_plugin.cpp, строка 75](../source/editor/73f2735a26796e.html#f5)

Удаляет указанный `control` из пользовательского интерфейса сеанса отладки на нижней панели отладчика.

<a id="entry-074a530b416698"></a>

### `send_message(message: String, data: Array = []) → void`

[editor_debugger_plugin.cpp, строка 81](../source/editor/73f2735a26796e.html#f6)

Отправляет указанное `message` на подключенный удаленный экземпляр, опционально передавая дополнительно `data`. См. [EngineDebugger](type-EngineDebugger.md) для получения этих сообщений.

<a id="entry-d8b7ac1ddf3aad"></a>

### `set_breakpoint(path: String, line: int, enabled: bool) → void`

[editor_debugger_plugin.cpp, строка 106](../source/editor/73f2735a26796e.html#f11)

Включает или отключает определенную точку останова на основе `enabled`, обновляя панель точек останова редактора соответствующим образом.

<a id="entry-3f2ed65be7abf2"></a>

### `toggle_profiler(profiler: String, enable: bool, data: Array = []) → void`

[editor_debugger_plugin.cpp, строка 86](../source/editor/73f2735a26796e.html#f7)

Переключить заданный `profiler` на подключенном удаленном экземпляре, опционально передавая дополнительно `data`. Подробнее см. [EngineProfiler](type-EngineProfiler.md).

## Сигналы

<a id="entry-5812b09206c50b"></a>

### `breaked(can_debug: bool)`

Вызывается, когда присоединенный удаленный экземпляр входит в состояние останова. Если `can_debug` равен `true`, удаленный экземпляр войдет в цикл отладки.

<a id="entry-614e0d11a9c558"></a>

### `continued()`

Вызывается, когда подключенный удаленный экземпляр выходит из состояния останова.

<a id="entry-6ec50e764228d5"></a>

### `started()`

Генерируется, когда к данному сеансу присоединяется удаленный экземпляр (т.е. сеанс становится активным).

<a id="entry-d65b351b7690ed"></a>

### `stopped()`

Генерируется, когда удаленный экземпляр отключается от данного сеанса (т. е. сеанс становится неактивным).

## Реализация в исходниках

- [editor/debugger/editor_debugger_plugin.cpp](../source/editor/73f2735a26796e.html)
