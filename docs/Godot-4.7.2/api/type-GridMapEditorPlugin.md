# GridMapEditorPlugin

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [EditorPlugin](type-EditorPlugin.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/gridmap/doc_classes/GridMapEditorPlugin.xml)

Редактор узлов [GridMap](type-GridMap.md).

GridMapEditorPlugin обеспечивает доступ к функциональным возможностям редактора [GridMap](type-GridMap.md).

editor · Создание экземпляра через ClassDB доступно

## Методы

<a id="entry-77d7b9d8a58c55"></a>

### `clear_selection() → void`

[grid_map_editor_plugin.cpp, строка 2046](../source/modules/02bcdbdaf13992.html#f52)

Отменяет выбор всех выбранных в данный момент ячеек.

<a id="entry-ff73a6faa2604d"></a>

### `get_current_grid_map() → GridMap`

[grid_map_editor_plugin.cpp, строка 2036](../source/modules/02bcdbdaf13992.html#f50)

Модификаторы `const`

Возвращает узел [GridMap](type-GridMap.md), который в данный момент редактируется редактором карты сетки.

<a id="entry-6c5e280e753bb4"></a>

### `get_selected_cells() → Array`

[grid_map_editor_plugin.cpp, строка 2061](../source/modules/02bcdbdaf13992.html#f55)

Модификаторы `const`

Возвращает массив [Vector3i](type-Vector3i.md) с координатами выбранных ячеек.

<a id="entry-840331227192e5"></a>

### `get_selected_palette_item() → int`

[grid_map_editor_plugin.cpp, строка 2082](../source/modules/02bcdbdaf13992.html#f57)

Модификаторы `const`

Возвращает индекс выбранного элемента [MeshLibrary](type-MeshLibrary.md) в палитре редактора карты сетки или `-1`, если элемент не выбран.
**Примечание:** Индексы могут быть не в том же порядке, в котором они отображаются в интерфейсе редактора.

<a id="entry-0e086c21310a2a"></a>

### `get_selection() → AABB`

[grid_map_editor_plugin.cpp, строка 2051](../source/modules/02bcdbdaf13992.html#f53)

Модификаторы `const`

Возвращает границы координат ячейки текущего выделения. Используйте `has_selection`, чтобы проверить, есть ли активное выделение.

<a id="entry-1a78a9a92ab70b"></a>

### `has_selection() → bool`

[grid_map_editor_plugin.cpp, строка 2056](../source/modules/02bcdbdaf13992.html#f54)

Модификаторы `const`

Возвращает `true`, если есть выбранные ячейки.

<a id="entry-9ab99eb73c6b0d"></a>

### `set_selected_palette_item(item: int) → void`

[grid_map_editor_plugin.cpp, строка 2066](../source/modules/02bcdbdaf13992.html#f56)

Модификаторы `const`

Выбирает элемент [MeshLibrary](type-MeshLibrary.md) с указанным индексом в палитре редактора карты сетки. Если указан отрицательный индекс, элемент не будет выбран. Если указано значение, большее последнего индекса, будет выбран последний элемент.
**Примечание:** Индексы могут быть не в том же порядке, в котором они отображаются в интерфейсе редактора.

<a id="entry-df24d05ec71b0c"></a>

### `set_selection(begin: Vector3i, end: Vector3i) → void`

[grid_map_editor_plugin.cpp, строка 2041](../source/modules/02bcdbdaf13992.html#f51)

Выбирает ячейки внутри указанных границ от `begin` до `end`.

## Реализация в исходниках

- [modules/gridmap/editor/grid_map_editor_plugin.cpp](../source/modules/02bcdbdaf13992.html)
- [modules/gridmap/editor/grid_map_editor_plugin.h](../source/modules/41bc6a7a7eeb49.html)
