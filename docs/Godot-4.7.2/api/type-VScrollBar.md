# VScrollBar

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [ScrollBar](type-ScrollBar.md) → [Range](type-Range.md) → [Control](type-Control.md) → [CanvasItem](type-CanvasItem.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/VScrollBar.xml)

Вертикальная полоса прокрутки, идущая сверху (мин.) вниз (макс.).

Вертикальная полоса прокрутки, обычно используемая для навигации по содержимому, выходящему за пределы видимой высоты элемента управления. Это элемент управления на основе [Range](type-Range.md), который идет сверху (min) вниз (max). Обратите внимание, что это направление противоположно направлению [VSlider](type-VSlider.md).

core · Создание экземпляра через ClassDB доступно

## Свойства

<a id="entry-334fd647ff02d8"></a>

### `size_flags_horizontal`

Тип `int` · Запись `set_h_size_flags` · Чтение `get_h_size_flags` · Переопределяет `Control` · Перечисление `Control.SizeFlags` · Битовая маска `true` · По умолчанию `0`

Свойство унаследовано от [Control](type-Control.md). Здесь приведено значение для VScrollBar.

Сообщает родительским узлам [Container](type-Container.md), как они должны изменить размер и разместить узел на оси X. Используйте комбинацию констант `SizeFlags`, чтобы изменить флаги. Посмотрите константы, чтобы узнать, что делает каждая из них.

<a id="entry-e89628ccaf1ae6"></a>

### `size_flags_vertical`

Тип `int` · Запись `set_v_size_flags` · Чтение `get_v_size_flags` · Переопределяет `Control` · Перечисление `Control.SizeFlags` · Битовая маска `true` · По умолчанию `1`

Свойство унаследовано от [Control](type-Control.md). Здесь приведено значение для VScrollBar.

Сообщает родительским узлам [Container](type-Container.md), как они должны изменить размер и разместить узел на оси Y. Используйте комбинацию констант `SizeFlags`, чтобы изменить флаги. Посмотрите константы, чтобы узнать, что делает каждая из них.

## Элементы темы

<a id="entry-a27eaadfd2a514"></a>

### `padding_left`

Категория темы `constant` · Тип `int` · По умолчанию `0`

Отступ между левым краем элемента `ScrollBar.scroll` и элементом `ScrollBar.grabber`.
**Примечание:** Чтобы применить вертикальный отступ, измените верхние/нижние поля содержимого элемента `ScrollBar.scroll`.

<a id="entry-1bfdbeb475052e"></a>

### `padding_right`

Категория темы `constant` · Тип `int` · По умолчанию `0`

Отступ между правым краем элемента `ScrollBar.scroll` и элементом `ScrollBar.grabber`.
**Примечание:** Чтобы применить вертикальный отступ, измените верхние/нижние поля содержимого элемента `ScrollBar.scroll`.

## Реализация в исходниках

- [scene/gui/scroll_bar.cpp](../source/scene/bc2ef64b830032.html)
- [scene/gui/scroll_bar.h](../source/scene/75c7fd26664a58.html)
