# AspectRatioContainer

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Container](type-Container.md) → [Control](type-Control.md) → [CanvasItem](type-CanvasItem.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/AspectRatioContainer.xml)

Контейнер, сохраняющий пропорции своих дочерних элементов управления.

Тип контейнера, который размещает свои дочерние элементы управления таким образом, чтобы автоматически сохранять их пропорции при изменении размера контейнера. Полезно, когда контейнер имеет динамический размер, а дочерние узлы должны соответствующим образом корректировать свои размеры, не теряя пропорций.

core · Создание экземпляра через ClassDB доступно

## Руководства

- [Using Containers](../manual/tutorials/ui/gui_containers.html)

## Свойства

<a id="entry-f8d8de1427d893"></a>

### `alignment_horizontal`

Тип `int` · Запись `set_alignment_horizontal` · Чтение `get_alignment_horizontal` · Перечисление `AspectRatioContainer.AlignmentMode` · По умолчанию `1`

Задает горизонтальное относительное положение дочерних элементов управления.

<a id="entry-76a10e8386ccdc"></a>

### `alignment_vertical`

Тип `int` · Запись `set_alignment_vertical` · Чтение `get_alignment_vertical` · Перечисление `AspectRatioContainer.AlignmentMode` · По умолчанию `1`

Задает вертикальное относительное положение дочерних элементов управления.

<a id="entry-293f1ec79ab79d"></a>

### `ratio`

Тип `float` · Запись `set_ratio` · Чтение `get_ratio` · По умолчанию `1.0`

Соотношение сторон, применяемое к дочерним элементам управления. Это ширина, деленная на высоту. Соотношение зависит от `stretch_mode`.

<a id="entry-6a3927a271fd06"></a>

### `stretch_mode`

Тип `int` · Запись `set_stretch_mode` · Чтение `get_stretch_mode` · Перечисление `AspectRatioContainer.StretchMode` · По умолчанию `2`

Режим растяжения, используемый для выравнивания дочерних элементов управления.

## Константы и перечисления

<a id="entry-a4e8ab9b2e05a0"></a>

### `STRETCH_WIDTH_CONTROLS_HEIGHT`

Значение `0` · Перечисление `StretchMode`

Высота дочерних элементов управления автоматически регулируется в зависимости от ширины контейнера.

<a id="entry-0f1b03241a5bac"></a>

### `STRETCH_HEIGHT_CONTROLS_WIDTH`

Значение `1` · Перечисление `StretchMode`

Ширина дочерних элементов управления автоматически регулируется в зависимости от высоты контейнера.

<a id="entry-758bbf756c0b7e"></a>

### `STRETCH_FIT`

Значение `2` · Перечисление `StretchMode`

Ограничивающий прямоугольник дочерних элементов управления автоматически подстраивается под размер контейнера, сохраняя при этом соотношение сторон.

<a id="entry-7f79c35af82b2d"></a>

### `STRETCH_COVER`

Значение `3` · Перечисление `StretchMode`

Ширина и высота дочерних элементов управления автоматически настраивается так, чтобы их ограничивающий прямоугольник покрывал всю область контейнера, сохраняя при этом соотношение сторон.
Когда ограничивающий прямоугольник дочерних элементов управления превышает размер контейнера и включен `Control.clip_contents`, это позволяет отображать только область контейнера, ограниченную его собственным ограничивающим прямоугольником.

<a id="entry-c82a0eb7d08acd"></a>

### `ALIGNMENT_BEGIN`

Значение `0` · Перечисление `AlignmentMode`

Выравнивает дочерние элементы управления по началу (слева или сверху) контейнера.

<a id="entry-64c44f27f00fd4"></a>

### `ALIGNMENT_CENTER`

Значение `1` · Перечисление `AlignmentMode`

Выравнивает дочерние элементы управления по центру контейнера.

<a id="entry-069dc98ae96f0e"></a>

### `ALIGNMENT_END`

Значение `2` · Перечисление `AlignmentMode`

Выравнивает дочерние элементы управления по краю (справа или снизу) контейнера.

## Дополнительные методы в дампе Windows

<a id="entry-7c19f61b2cefc6"></a>

### `set_ratio(ratio: float) → void`

[aspect_ratio_container.cpp, строка 49](../source/scene/5e6ac84f6017a9.html#f1)

Записывает значение свойства `ratio`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-4182bac18ddcc9"></a>

### `get_ratio() → float`

[aspect_ratio_container.h, строка 64](../source/scene/2f927ac41c5a9d.html#f0)

Возвращает значение свойства `ratio`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-99b760a49b73f1"></a>

### `set_stretch_mode(stretch_mode: enum::AspectRatioContainer.StretchMode) → void`

[aspect_ratio_container.cpp, строка 57](../source/scene/5e6ac84f6017a9.html#f2)

Записывает значение свойства `stretch_mode`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-2bbb39e8f91f0e"></a>

### `get_stretch_mode() → enum::AspectRatioContainer.StretchMode`

[aspect_ratio_container.h, строка 67](../source/scene/2f927ac41c5a9d.html#f1)

Возвращает значение свойства `stretch_mode`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-4bfda9a5311f1b"></a>

### `set_alignment_horizontal(alignment_horizontal: enum::AspectRatioContainer.AlignmentMode) → void`

[aspect_ratio_container.cpp, строка 65](../source/scene/5e6ac84f6017a9.html#f3)

Записывает значение свойства `alignment_horizontal`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-9d004b4765277c"></a>

### `get_alignment_horizontal() → enum::AspectRatioContainer.AlignmentMode`

[aspect_ratio_container.h, строка 70](../source/scene/2f927ac41c5a9d.html#f2)

Возвращает значение свойства `alignment_horizontal`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-67ea3efc8e2902"></a>

### `set_alignment_vertical(alignment_vertical: enum::AspectRatioContainer.AlignmentMode) → void`

[aspect_ratio_container.cpp, строка 73](../source/scene/5e6ac84f6017a9.html#f4)

Записывает значение свойства `alignment_vertical`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-0fe708a2ddf119"></a>

### `get_alignment_vertical() → enum::AspectRatioContainer.AlignmentMode`

[aspect_ratio_container.h, строка 73](../source/scene/2f927ac41c5a9d.html#f3)

Возвращает значение свойства `alignment_vertical`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/gui/aspect_ratio_container.cpp](../source/scene/5e6ac84f6017a9.html)
- [scene/gui/aspect_ratio_container.h](../source/scene/2f927ac41c5a9d.html)
