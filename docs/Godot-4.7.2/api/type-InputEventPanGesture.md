# InputEventPanGesture

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [InputEventGesture](type-InputEventGesture.md) → [InputEventWithModifiers](type-InputEventWithModifiers.md) → [InputEventFromWindow](type-InputEventFromWindow.md) → [InputEvent](type-InputEvent.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/InputEventPanGesture.xml)

Представляет собой жест панорамирования.

Сохраняет информацию о жестах панорамирования. Жест панорамирования выполняется, когда пользователь проводит по сенсорному экрану двумя пальцами. Обычно он используется для панорамирования/прокрутки.
**Примечание:** На Android для этого требуется включить настройку проекта `ProjectSettings.input_devices/pointing/android/enable_pan_and_scale_gestures`.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [Using InputEvent](../manual/tutorials/inputs/inputevent.html)

## Свойства

<a id="entry-48f19c4b4edd1c"></a>

### `delta`

Тип `Vector2` · Запись `set_delta` · Чтение `get_delta` · По умолчанию `Vector2(0, 0)`

Объем панорамирования с момента последнего события панорамирования.

## Дополнительные методы в дампе Windows

<a id="entry-f5804b319cb8af"></a>

### `set_delta(delta: Vector2) → void`

[input_event.cpp, строка 1758](../source/core/bd2f150d9c6b41.html#f182)

Записывает значение свойства `delta`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b42792125105a3"></a>

### `get_delta() → Vector2`

[input_event.cpp, строка 1762](../source/core/bd2f150d9c6b41.html#f183)

Возвращает значение свойства `delta`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [core/input/input_event.cpp](../source/core/bd2f150d9c6b41.html)
- [core/input/input_event.h](../source/core/a202bf85a65f84.html)
