# OpenXRSpatialComponentMesh3DList

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [OpenXRSpatialComponentData](type-OpenXRSpatialComponentData.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/openxr/doc_classes/OpenXRSpatialComponentMesh3DList.xml)

Объект для хранения данных результатов запросов mesh3d.

Объект для хранения данных результатов запроса в виде 3D-сетки при вызове метода `OpenXRSpatialEntityExtension.query_snapshot`.

**experimental** 

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-e3b8f958a54bf2"></a>

### `get_mesh(index: int) → Mesh`

[openxr_spatial_entities.cpp, строка 525](../source/modules/dff4e47a2b4e69.html#f52)

Модификаторы `const`

Возвращает сетку для объекта по этому `index`.

<a id="entry-1ca680642ff3bc"></a>

### `get_transform(index: int) → Transform3D`

[openxr_spatial_entities.cpp, строка 516](../source/modules/dff4e47a2b4e69.html#f51)

Модификаторы `const`

Возвращает преобразование для позиционирования нашей сетки для объекта в точке с индексом `index`.

## Реализация в исходниках

- [modules/openxr/extensions/spatial_entities/openxr_spatial_entities.cpp](../source/modules/dff4e47a2b4e69.html)
