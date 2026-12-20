# InputEventMagnifyGesture

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [InputEventGesture](type-InputEventGesture.md) → [InputEventWithModifiers](type-InputEventWithModifiers.md) → [InputEventFromWindow](type-InputEventFromWindow.md) → [InputEvent](type-InputEvent.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/InputEventMagnifyGesture.xml)

Представляет собой увеличительный жест.

Сохраняет коэффициент увеличительного сенсорного жеста. Обычно это выполняется, когда пользователь сжимает сенсорный экран и используется для увеличения/уменьшения масштаба.
**Примечание:** На Android для этого требуется включить настройку проекта `ProjectSettings.input_devices/pointing/android/enable_pan_and_scale_gestures`.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [Using InputEvent](../manual/tutorials/inputs/inputevent.html)

## Свойства

<a id="entry-9f2f8f6a6a5a8e"></a>

### `factor`

Тип `float` · Запись `set_factor` · Чтение `get_factor` · По умолчанию `1.0`

Значение (или дельта) события. Тем ближе это значение к `1.0`, чем медленнее выполняется жест.

## Дополнительные методы в дампе Windows

<a id="entry-f0eb5a6ad8ee07"></a>

### `set_factor(factor: float) → void`

[input_event.cpp, строка 1716](../source/core/bd2f150d9c6b41.html#f176)

Записывает значение свойства `factor`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-7f101bce278d9a"></a>

### `get_factor() → float`

[input_event.cpp, строка 1720](../source/core/bd2f150d9c6b41.html#f177)

Возвращает значение свойства `factor`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [core/input/input_event.cpp](../source/core/bd2f150d9c6b41.html)
- [core/input/input_event.h](../source/core/a202bf85a65f84.html)
