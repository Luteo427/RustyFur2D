# CanvasModulate

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Node2D](type-Node2D.md) → [CanvasItem](type-CanvasItem.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/CanvasModulate.xml)

Узел, который применяет цветовой оттенок к холсту.

[CanvasModulate](type-CanvasModulate.md) применяет цветовой оттенок ко всем узлам на холсте. Только один может быть использован для тонирования холста, но [CanvasLayer](type-CanvasLayer.md)s могут использоваться для независимого рендеринга вещей.

core · Создание экземпляра через ClassDB доступно

## Руководства

- [2D lights and shadows](../manual/tutorials/2d/2d_lights_and_shadows.html)

## Свойства

<a id="entry-da950eb218d3eb"></a>

### `color`

Тип `Color` · Запись `set_color` · Чтение `get_color` · По умолчанию `Color(1, 1, 1, 1)` · keywords `colour`

Цвет оттенка, который следует применить.

## Дополнительные методы в дампе Windows

<a id="entry-5852d14330e554"></a>

### `set_color(color: Color) → void`

[canvas_modulate.cpp, строка 109](../source/scene/cbb74cc48b58de.html#f3)

Записывает значение свойства `color`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-465d04b33bcdb0"></a>

### `get_color() → Color`

[canvas_modulate.cpp, строка 116](../source/scene/cbb74cc48b58de.html#f4)

Возвращает значение свойства `color`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/2d/canvas_modulate.cpp](../source/scene/cbb74cc48b58de.html)
