# InputEventJoypadButton

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [InputEvent](type-InputEvent.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/InputEventJoypadButton.xml)

Представляет собой нажатие или отпускание кнопки геймпада.

Тип входного события для кнопок геймпада. Для аналоговых джойстиков и джойстиков геймпада см. [InputEventJoypadMotion](type-InputEventJoypadMotion.md).

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [Using InputEvent](../manual/tutorials/inputs/inputevent.html)

## Свойства

<a id="entry-2c6b0dcecced64"></a>

### `button_index`

Тип `int` · Запись `set_button_index` · Чтение `get_button_index` · Перечисление `JoyButton` · По умолчанию `0`

Идентификатор кнопки. Одна из констант кнопки `JoyButton`.

<a id="entry-f689db92680c6c"></a>

### `pressed`

Тип `bool` · Запись `set_pressed` · Чтение `is_pressed` · По умолчанию `false`

Если `true`, кнопка находится в нажатом состоянии. Если `false`, кнопка находится в отпущенном состоянии.

<a id="entry-79b722b0976233"></a>

### `pressure`

Тип `float` · Запись `set_pressure` · Чтение `get_pressure` · По умолчанию `0.0`

Устаревшее поле события кнопки геймпада. В событиях, создаваемых самим движком, значение равно нулю.

**deprecated** Это свойство никогда не устанавливается движком и всегда равно `0`.

## Дополнительные методы в дампе Windows

<a id="entry-101d4d583eb774"></a>

### `set_button_index(button_index: enum::JoyButton) → void`

[input_event.cpp, строка 1229](../source/core/bd2f150d9c6b41.html#f114)

Записывает значение свойства `button_index`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-32a2c41bad4706"></a>

### `get_button_index() → enum::JoyButton`

[input_event.cpp, строка 1234](../source/core/bd2f150d9c6b41.html#f115)

Возвращает значение свойства `button_index`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-723512a2397cb8"></a>

### `set_pressure(pressure: float) → void`

[input_event.cpp, строка 1242](../source/core/bd2f150d9c6b41.html#f117)

Записывает значение свойства `pressure`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-9a82d0f0499ae9"></a>

### `get_pressure() → float`

[input_event.cpp, строка 1246](../source/core/bd2f150d9c6b41.html#f118)

Возвращает значение свойства `pressure`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-4ccc02c538a989"></a>

### `set_pressed(pressed: bool) → void`

[input_event.cpp, строка 1238](../source/core/bd2f150d9c6b41.html#f116)

Записывает значение свойства `pressed`. Ограничения и смысл значения приведены в описании свойства выше.

## Реализация в исходниках

- [core/input/input_event.cpp](../source/core/bd2f150d9c6b41.html)
- [core/input/input_event.h](../source/core/a202bf85a65f84.html)
