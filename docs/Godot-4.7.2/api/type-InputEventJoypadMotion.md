# InputEventJoypadMotion

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [InputEvent](type-InputEvent.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/InputEventJoypadMotion.xml)

Представляет собой движения осей (например, джойстика или аналоговых триггеров) с геймпада.

Сохраняет информацию о движениях джойстика. Один [InputEventJoypadMotion](type-InputEventJoypadMotion.md) представляет одну ось за раз. Для кнопок геймпада см. [InputEventJoypadButton](type-InputEventJoypadButton.md).

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [Using InputEvent](../manual/tutorials/inputs/inputevent.html)

## Свойства

<a id="entry-bcc9ad62eafc53"></a>

### `axis`

Тип `int` · Запись `set_axis` · Чтение `get_axis` · Перечисление `JoyAxis` · По умолчанию `0`

Идентификатор оси.

<a id="entry-f1ad4cf80cff48"></a>

### `axis_value`

Тип `float` · Запись `set_axis_value` · Чтение `get_axis_value` · По умолчанию `0.0`

Текущее положение джойстика на данной оси. Значение находится в диапазоне от `-1.0` до `1.0`. Значение `0` означает, что ось находится в состоянии покоя.

## Дополнительные методы в дампе Windows

<a id="entry-44fe75ba64f8c9"></a>

### `set_axis(axis: enum::JoyAxis) → void`

[input_event.cpp, строка 1112](../source/core/bd2f150d9c6b41.html#f104)

Записывает значение свойства `axis`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-9873fc0e64e908"></a>

### `get_axis() → enum::JoyAxis`

[input_event.cpp, строка 1119](../source/core/bd2f150d9c6b41.html#f105)

Возвращает значение свойства `axis`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-f28aede6a3b4d2"></a>

### `set_axis_value(axis_value: float) → void`

[input_event.cpp, строка 1123](../source/core/bd2f150d9c6b41.html#f106)

Записывает значение свойства `axis_value`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-093226d9c46271"></a>

### `get_axis_value() → float`

[input_event.cpp, строка 1129](../source/core/bd2f150d9c6b41.html#f107)

Возвращает значение свойства `axis_value`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [core/input/input_event.cpp](../source/core/bd2f150d9c6b41.html)
- [core/input/input_event.h](../source/core/a202bf85a65f84.html)
