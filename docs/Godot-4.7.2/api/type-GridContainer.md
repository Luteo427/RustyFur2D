# GridContainer

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Container](type-Container.md) → [Control](type-Control.md) → [CanvasItem](type-CanvasItem.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/GridContainer.xml)

Контейнер, который размещает свои дочерние элементы управления в виде сетки.

[GridContainer](type-GridContainer.md) размещает свои дочерние элементы управления в сетке. Количество столбцов указывается свойством `columns`, тогда как количество строк зависит от того, сколько их необходимо для дочерних элементов управления. Количество строк и столбцов сохраняется для каждого размера контейнера.
**Примечание:** [GridContainer](type-GridContainer.md) работает только с дочерними узлами, унаследованными от [Control](type-Control.md). Он не будет переупорядочивать дочерние узлы, унаследованные от [Node2D](type-Node2D.md).

core · Создание экземпляра через ClassDB доступно

## Руководства

- [Using Containers](../manual/tutorials/ui/gui_containers.html)
- [Operating System Testing Demo](https://godotengine.org/asset-library/asset/2789)

## Свойства

<a id="entry-a5cb8aebb53da8"></a>

### `columns`

Тип `int` · Запись `set_columns` · Чтение `get_columns` · По умолчанию `1`

Количество столбцов в [GridContainer](type-GridContainer.md). При изменении [GridContainer](type-GridContainer.md) переупорядочивает свои дочерние элементы, полученные из Control, чтобы соответствовать новому макету.

## Элементы темы

<a id="entry-47216ba98442fd"></a>

### `h_separation`

Категория темы `constant` · Тип `int` · По умолчанию `4`

Горизонтальное разделение дочерних узлов.

<a id="entry-efe3066e49da22"></a>

### `v_separation`

Категория темы `constant` · Тип `int` · По умолчанию `4`

Вертикальное разделение дочерних узлов.

## Дополнительные методы в дампе Windows

<a id="entry-84b1acec0c3b62"></a>

### `set_columns(columns: int) → void`

[grid_container.cpp, строка 351](../source/scene/c558245b8de475.html#f2)

Записывает значение свойства `columns`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a69eb9d3035de0"></a>

### `get_columns() → int`

[grid_container.cpp, строка 363](../source/scene/c558245b8de475.html#f3)

Возвращает значение свойства `columns`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/gui/grid_container.cpp](../source/scene/c558245b8de475.html)
