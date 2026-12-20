# OpenXRSpatialComponentPolygon2DList

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [OpenXRSpatialComponentData](type-OpenXRSpatialComponentData.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/openxr/doc_classes/OpenXRSpatialComponentPolygon2DList.xml)

Объект для хранения данных результатов запросов polygon2d.

Объект для хранения данных результатов запроса в виде 2D полигонов при вызове `OpenXRSpatialEntityExtension.query_snapshot`.

**experimental** 

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-1ca680642ff3bc"></a>

### `get_transform(index: int) → Transform3D`

[openxr_spatial_plane_tracking.cpp, строка 202](../source/modules/11a343b979f6b4.html#f17)

Модификаторы `const`

Возвращает преобразование для позиционирования полигона относительно объекта в точке с `index`.

<a id="entry-3c071fc2493242"></a>

### `get_vertices(snapshot: RID, index: int) → PackedVector2Array`

[openxr_spatial_plane_tracking.cpp, строка 211](../source/modules/11a343b979f6b4.html#f18)

Модификаторы `const`

Возвращает вершины полигона для объекта, находящегося по этому `index`.

## Реализация в исходниках

- [modules/openxr/extensions/spatial_entities/openxr_spatial_plane_tracking.cpp](../source/modules/11a343b979f6b4.html)
