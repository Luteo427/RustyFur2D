# InputEventScreenTouch

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [InputEventFromWindow](type-InputEventFromWindow.md) → [InputEvent](type-InputEvent.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/InputEventScreenTouch.xml)

Представляет собой событие касания экрана.

Сохраняет информацию о событиях ввода мультитач-нажатия/отпускания. Поддерживает сенсорное нажатие, сенсорное отпускание и `index` для подсчета и порядка мультитач.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [Using InputEvent](../manual/tutorials/inputs/inputevent.html)

## Свойства

<a id="entry-a5a6faf0f8029d"></a>

### `canceled`

Тип `bool` · Запись `set_canceled` · Чтение `is_canceled` · По умолчанию `false`

Если `true`, событие касания отменено.

<a id="entry-0c8bda14dd3e56"></a>

### `double_tap`

Тип `bool` · Запись `set_double_tap` · Чтение `is_double_tap` · По умолчанию `false`

Если `true`, состояние касания — двойное касание.

<a id="entry-5c2d3e20991514"></a>

### `index`

Тип `int` · Запись `set_index` · Чтение `get_index` · По умолчанию `0`

Индекс касания в случае события мультитача. Один индекс = один палец.

<a id="entry-f9f73e2e142a3f"></a>

### `position`

Тип `Vector2` · Запись `set_position` · Чтение `get_position` · По умолчанию `Vector2(0, 0)`

Положение касания в области просмотра, в которой находится узел, с использованием системы координат этой области просмотра (viewport).

<a id="entry-f689db92680c6c"></a>

### `pressed`

Тип `bool` · Запись `set_pressed` · Чтение `is_pressed` · По умолчанию `false`

Если `true`, состояние касания — нажатие. Если `false`, состояние касания — отпущено.

## Дополнительные методы в дампе Windows

<a id="entry-6a3949fa2d7e60"></a>

### `set_index(index: int) → void`

[input_event.cpp, строка 1351](../source/core/bd2f150d9c6b41.html#f125)

Записывает значение свойства `index`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-555de9b8c35a74"></a>

### `get_index() → int`

[input_event.cpp, строка 1355](../source/core/bd2f150d9c6b41.html#f126)

Возвращает значение свойства `index`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-abced804fe6b76"></a>

### `set_position(position: Vector2) → void`

[input_event.cpp, строка 1359](../source/core/bd2f150d9c6b41.html#f127)

Записывает значение свойства `position`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-00dc35fe223535"></a>

### `get_position() → Vector2`

[input_event.cpp, строка 1363](../source/core/bd2f150d9c6b41.html#f128)

Возвращает значение свойства `position`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-4ccc02c538a989"></a>

### `set_pressed(pressed: bool) → void`

[input_event.cpp, строка 1367](../source/core/bd2f150d9c6b41.html#f129)

Записывает значение свойства `pressed`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-1304d6eaccdd82"></a>

### `set_canceled(canceled: bool) → void`

[input_event.cpp, строка 1371](../source/core/bd2f150d9c6b41.html#f130)

Записывает значение свойства `canceled`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-847901c2be8484"></a>

### `set_double_tap(double_tap: bool) → void`

[input_event.cpp, строка 1375](../source/core/bd2f150d9c6b41.html#f131)

Записывает значение свойства `double_tap`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-3ec8f97393913c"></a>

### `is_double_tap() → bool`

[input_event.cpp, строка 1378](../source/core/bd2f150d9c6b41.html#f132)

Возвращает значение свойства `double_tap`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [core/input/input_event.cpp](../source/core/bd2f150d9c6b41.html)
- [core/input/input_event.h](../source/core/a202bf85a65f84.html)
