# CenterContainer

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Container](type-Container.md) → [Control](type-Control.md) → [CanvasItem](type-CanvasItem.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/CenterContainer.xml)

Контейнер, в центре которого находятся дочерние элементы управления.

[CenterContainer](type-CenterContainer.md) — это контейнер, который сохраняет все дочерние элементы управления в центре при их минимальном размере.

core · Создание экземпляра через ClassDB доступно

## Руководства

- [Using Containers](../manual/tutorials/ui/gui_containers.html)

## Свойства

<a id="entry-0db0065649d665"></a>

### `use_top_left`

Тип `bool` · Запись `set_use_top_left` · Чтение `is_using_top_left` · По умолчанию `false`

Если `true`, то дочерние элементы центрируются относительно верхнего левого угла [CenterContainer](type-CenterContainer.md).

## Дополнительные методы в дампе Windows

<a id="entry-f246a286576ef2"></a>

### `set_use_top_left(enable: bool) → void`

[center_container.cpp, строка 69](../source/scene/59259bee1ae31a.html#f2)

Записывает значение свойства `use_top_left`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-caec4cbc17406b"></a>

### `is_using_top_left() → bool`

[center_container.cpp, строка 80](../source/scene/59259bee1ae31a.html#f3)

Возвращает значение свойства `use_top_left`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/gui/center_container.cpp](../source/scene/59259bee1ae31a.html)
