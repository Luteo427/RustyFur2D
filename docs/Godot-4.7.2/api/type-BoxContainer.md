# BoxContainer

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Container](type-Container.md) → [Control](type-Control.md) → [CanvasItem](type-CanvasItem.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/BoxContainer.xml)

Контейнер, который располагает свои дочерние элементы управления горизонтально или вертикально.

Контейнер, который располагает свои дочерние элементы управления горизонтально или вертикально, автоматически перестраивая их при изменении их минимального размера.

core · Создание экземпляра через ClassDB доступно

## Руководства

- [Using Containers](../manual/tutorials/ui/gui_containers.html)

## Методы

<a id="entry-7c57c8c1cdb4b6"></a>

### `add_spacer(begin: bool) → Control`

[box_container.cpp, строка 383](../source/scene/924c1044ccc7e0.html#f10)

Добавляет узел [Control](type-Control.md) в поле в качестве разделителя. Если `begin` равен `true`, он вставит узел [Control](type-Control.md) перед всеми остальными дочерними элементами.

## Свойства

<a id="entry-c1c8c7be3ed915"></a>

### `alignment`

Тип `int` · Запись `set_alignment` · Чтение `get_alignment` · Перечисление `BoxContainer.AlignmentMode` · По умолчанию `0`

Выравнивание дочерних элементов контейнера (должно быть одним из `ALIGNMENT_BEGIN`, `ALIGNMENT_CENTER` или `ALIGNMENT_END`).

<a id="entry-dbeb3198c66da5"></a>

### `vertical`

Тип `bool` · Запись `set_vertical` · Чтение `is_vertical` · По умолчанию `false`

Если `true`, [BoxContainer](type-BoxContainer.md) расположит свои дочерние элементы вертикально, а не горизонтально.
Нельзя изменить при использовании [HBoxContainer](type-HBoxContainer.md) и [VBoxContainer](type-VBoxContainer.md).

## Элементы темы

<a id="entry-5e5e1e44c54883"></a>

### `separation`

Категория темы `constant` · Тип `int` · По умолчанию `4`

Расстояние между элементами [BoxContainer](type-BoxContainer.md) в пикселях.

## Константы и перечисления

<a id="entry-c82a0eb7d08acd"></a>

### `ALIGNMENT_BEGIN`

Значение `0` · Перечисление `AlignmentMode`

Дочерние элементы управления будут расположены в начале контейнера, т. е. сверху, если ориентация вертикальная, слева, если ориентация горизонтальная (справа для макета RTL).

<a id="entry-64c44f27f00fd4"></a>

### `ALIGNMENT_CENTER`

Значение `1` · Перечисление `AlignmentMode`

Дочерние элементы управления будут размещены в центре контейнера.

<a id="entry-069dc98ae96f0e"></a>

### `ALIGNMENT_END`

Значение `2` · Перечисление `AlignmentMode`

Дочерние элементы управления будут располагаться в конце контейнера, т. е. внизу, если ориентация вертикальная, справа, если ориентация горизонтальная (слева для макета RTL).

## Дополнительные методы в дампе Windows

<a id="entry-ce949d439429e0"></a>

### `set_alignment(alignment: enum::BoxContainer.AlignmentMode) → void`

[box_container.cpp, строка 360](../source/scene/924c1044ccc7e0.html#f6)

Записывает значение свойства `alignment`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-efd1d05da4ba99"></a>

### `get_alignment() → enum::BoxContainer.AlignmentMode`

[box_container.cpp, строка 368](../source/scene/924c1044ccc7e0.html#f7)

Возвращает значение свойства `alignment`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-a45bfe4c886b98"></a>

### `set_vertical(vertical: bool) → void`

[box_container.cpp, строка 372](../source/scene/924c1044ccc7e0.html#f8)

Записывает значение свойства `vertical`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-07940723d3bb00"></a>

### `is_vertical() → bool`

[box_container.cpp, строка 379](../source/scene/924c1044ccc7e0.html#f9)

Возвращает значение свойства `vertical`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/gui/box_container.cpp](../source/scene/924c1044ccc7e0.html)
