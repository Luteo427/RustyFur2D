# ColorRect

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Control](type-Control.md) → [CanvasItem](type-CanvasItem.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/ColorRect.xml)

Элемент управления, отображающий сплошной цветной прямоугольник.

Отображает прямоугольник, заполненный сплошным `colors`. Если вам нужно отобразить только границу, рассмотрите возможность использования [Panel](type-Panel.md).

core · Создание экземпляра через ClassDB доступно

## Руководства

- [2D Dodge The Creeps Demo](https://godotengine.org/asset-library/asset/2712)

## Свойства

<a id="entry-da950eb218d3eb"></a>

### `color`

Тип `Color` · Запись `set_color` · Чтение `get_color` · По умолчанию `Color(1, 1, 1, 1)` · keywords `colour`

Цвет заливки прямоугольника.

## Дополнительные методы в дампе Windows

<a id="entry-5852d14330e554"></a>

### `set_color(color: Color) → void`

[color_rect.cpp, строка 36](../source/scene/2bc0078582bcd6.html#f0)

Записывает значение свойства `color`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-465d04b33bcdb0"></a>

### `get_color() → Color`

[color_rect.cpp, строка 45](../source/scene/2bc0078582bcd6.html#f1)

Возвращает значение свойства `color`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/gui/color_rect.cpp](../source/scene/2bc0078582bcd6.html)
