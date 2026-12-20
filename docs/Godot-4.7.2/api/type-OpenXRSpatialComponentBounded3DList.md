# OpenXRSpatialComponentBounded3DList

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [OpenXRSpatialComponentData](type-OpenXRSpatialComponentData.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/openxr/doc_classes/OpenXRSpatialComponentBounded3DList.xml)

Объект для хранения данных результатов запроса bounded3d.

Объект для хранения данных о результатах запроса в виде трехмерной ограничивающей рамки при вызове метода `OpenXRSpatialEntityExtension.query_snapshot`.

**experimental** 

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-91a2568f460bd2"></a>

### `get_center_pose(index: int) → Transform3D`

[openxr_spatial_entities.cpp, строка 337](../source/modules/dff4e47a2b4e69.html#f33)

Модификаторы `const`

Возвращает центр ограничивающего прямоугольника для объекта в этой точке `index`.

<a id="entry-38563a856dcf8a"></a>

### `get_size(index: int) → Vector3`

[openxr_spatial_entities.cpp, строка 346](../source/modules/dff4e47a2b4e69.html#f34)

Модификаторы `const`

Возвращает размер ограничивающего прямоугольника для объекта по этому `index`.

## Реализация в исходниках

- [modules/openxr/extensions/spatial_entities/openxr_spatial_entities.cpp](../source/modules/dff4e47a2b4e69.html)
