# HScrollBar

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [ScrollBar](type-ScrollBar.md) → [Range](type-Range.md) → [Control](type-Control.md) → [CanvasItem](type-CanvasItem.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/HScrollBar.xml)

Горизонтальная полоса прокрутки, идущая слева (мин.) направо (макс.).

Горизонтальная полоса прокрутки, обычно используемая для навигации по содержимому, выходящему за пределы видимой ширины элемента управления. Это элемент управления на основе [Range](type-Range.md) и идет слева (min) направо (max).

core · Создание экземпляра через ClassDB доступно

## Элементы темы

<a id="entry-49c86781228f2a"></a>

### `padding_bottom`

Категория темы `constant` · Тип `int` · По умолчанию `0`

Отступ между нижней частью элемента `ScrollBar.scroll` и элементом `ScrollBar.grabber`.
**Примечание:** Чтобы применить горизонтальный отступ, измените левые/правые поля содержимого элемента `ScrollBar.scroll`.

<a id="entry-d025c3178992af"></a>

### `padding_top`

Категория темы `constant` · Тип `int` · По умолчанию `0`

Отступ между верхней частью элемента `ScrollBar.scroll` и элементом `ScrollBar.grabber`.
**Примечание:** Чтобы применить горизонтальный отступ, измените левые/правые поля содержимого элемента `ScrollBar.scroll`.

## Реализация в исходниках

- [scene/gui/scroll_bar.cpp](../source/scene/bc2ef64b830032.html)
- [scene/gui/scroll_bar.h](../source/scene/75c7fd26664a58.html)
