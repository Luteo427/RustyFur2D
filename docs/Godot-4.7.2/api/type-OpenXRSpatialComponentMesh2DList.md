# OpenXRSpatialComponentMesh2DList

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [OpenXRSpatialComponentData](type-OpenXRSpatialComponentData.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/openxr/doc_classes/OpenXRSpatialComponentMesh2DList.xml)

Объект для хранения данных результатов запросов mesh2d.

Объект для хранения данных результатов запроса в виде 2D-сетки при вызове метода `OpenXRSpatialEntityExtension.query_snapshot`.

**experimental** 

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-1758fe9acb1a5f"></a>

### `get_indices(snapshot: RID, index: int) → PackedInt32Array`

[openxr_spatial_entities.cpp, строка 439](../source/modules/dff4e47a2b4e69.html#f46)

Модификаторы `const`

Возвращает индексы (indices) сетки для объекта по этому адресу `index`.

<a id="entry-1ca680642ff3bc"></a>

### `get_transform(index: int) → Transform3D`

[openxr_spatial_entities.cpp, строка 413](../source/modules/dff4e47a2b4e69.html#f44)

Модификаторы `const`

Возвращает преобразование для позиционирования нашей сетки для объекта в точке с индексом `index`.

<a id="entry-3c071fc2493242"></a>

### `get_vertices(snapshot: RID, index: int) → PackedVector2Array`

[openxr_spatial_entities.cpp, строка 422](../source/modules/dff4e47a2b4e69.html#f45)

Модификаторы `const`

Возвращает вершины сетки для объекта по этому `index`.

## Реализация в исходниках

- [modules/openxr/extensions/spatial_entities/openxr_spatial_entities.cpp](../source/modules/dff4e47a2b4e69.html)
