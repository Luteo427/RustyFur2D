# Separator

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Control](type-Control.md) → [CanvasItem](type-CanvasItem.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/Separator.xml)

Абстрактный базовый класс для разделителей.

Абстрактный базовый класс для разделителей, используемых для разделения других элементов управления. [Separator](type-Separator.md)-ы являются чисто визуальными и обычно рисуются как [StyleBoxLine](type-StyleBoxLine.md).

core · Создание экземпляра через ClassDB отключено

## Элементы темы

<a id="entry-5e5e1e44c54883"></a>

### `separation`

Категория темы `constant` · Тип `int` · По умолчанию `0`

Размер области, охватываемой разделителем. Фактически работает как минимальная ширина/высота.

<a id="entry-239e7dee2634a5"></a>

### `separator`

Категория темы `style` · Тип `StyleBox`

Стиль для разделительной линии. Лучше всего работает с [StyleBoxLine](type-StyleBoxLine.md) (не забудьте включить `StyleBoxLine.vertical` для [VSeparator](type-VSeparator.md)).

## Реализация в исходниках

- [scene/gui/separator.cpp](../source/scene/1fa2d67c30cc39.html)
