# InputEventFromWindow

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [InputEvent](type-InputEvent.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/InputEventFromWindow.xml)

Абстрактный базовый класс для событий ввода на основе [Viewport](type-Viewport.md).

InputEventFromWindow представляет события, полученные конкретно окнами. Сюда входят события мыши, события клавиатуры в окнах с фокусом или действия сенсорного экрана.

core · Создание экземпляра через ClassDB отключено · Объект со счётчиком ссылок

## Свойства

<a id="entry-71c07132850376"></a>

### `window_id`

Тип `int` · Запись `set_window_id` · Чтение `get_window_id` · По умолчанию `0`

Идентификатор [Window](type-Window.md), получившего это событие.

## Дополнительные методы в дампе Windows

<a id="entry-9bdf2dfcd05846"></a>

### `set_window_id(id: int) → void`

[input_event.cpp, строка 149](../source/core/bd2f150d9c6b41.html#f17)

Записывает значение свойства `window_id`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-c113c60a4f74e2"></a>

### `get_window_id() → int`

[input_event.cpp, строка 154](../source/core/bd2f150d9c6b41.html#f18)

Возвращает значение свойства `window_id`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [core/input/input_event.cpp](../source/core/bd2f150d9c6b41.html)
