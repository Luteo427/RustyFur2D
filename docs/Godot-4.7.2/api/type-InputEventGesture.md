# InputEventGesture

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [InputEventWithModifiers](type-InputEventWithModifiers.md) → [InputEventFromWindow](type-InputEventFromWindow.md) → [InputEvent](type-InputEvent.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/InputEventGesture.xml)

Абстрактный базовый класс для сенсорных жестов.

InputEventGestures отправляются, когда пользователь выполняет поддерживаемый жест на сенсорном экране. Жесты не могут быть эмулированы с помощью мыши, поскольку они обычно требуют мультитач.

core · Создание экземпляра через ClassDB отключено · Объект со счётчиком ссылок

## Руководства

- [Using InputEvent](../manual/tutorials/inputs/inputevent.html)

## Свойства

<a id="entry-0f11ed4fe2bd3d"></a>

### `device`

Тип `int` · Запись `set_device` · Чтение `get_device` · Переопределяет `InputEvent` · По умолчанию `0`

Свойство унаследовано от [InputEvent](type-InputEvent.md). Здесь приведено значение для InputEventGesture.

Идентификатор устройства события.
**Примечание:** `device` может быть отрицательным для особых случаев использования, которые не относятся к устройствам, физически присутствующим в системе. См. `DEVICE_ID_EMULATION`.

<a id="entry-f9f73e2e142a3f"></a>

### `position`

Тип `Vector2` · Запись `set_position` · Чтение `get_position` · По умолчанию `Vector2(0, 0)`

Локальная позиция жеста относительно [Viewport](type-Viewport.md). Если используется в `Control._gui_input`, позиция определяется относительно текущего [Control](type-Control.md), который получил этот жест.

## Дополнительные методы в дампе Windows

<a id="entry-abced804fe6b76"></a>

### `set_position(position: Vector2) → void`

[input_event.cpp, строка 1699](../source/core/bd2f150d9c6b41.html#f173)

Записывает значение свойства `position`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-00dc35fe223535"></a>

### `get_position() → Vector2`

[input_event.cpp, строка 1710](../source/core/bd2f150d9c6b41.html#f175)

Возвращает значение свойства `position`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [core/input/input_event.cpp](../source/core/bd2f150d9c6b41.html)
