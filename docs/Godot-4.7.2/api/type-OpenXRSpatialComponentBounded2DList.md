# OpenXRSpatialComponentBounded2DList

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [OpenXRSpatialComponentData](type-OpenXRSpatialComponentData.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/openxr/doc_classes/OpenXRSpatialComponentBounded2DList.xml)

Объект для хранения данных результатов запроса bounded2d.

Объект для хранения данных результата запроса в виде двумерного ограничивающего прямоугольника при вызове метода `OpenXRSpatialEntityExtension.query_snapshot`.

**experimental** 

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-91a2568f460bd2"></a>

### `get_center_pose(index: int) → Transform3D`

[openxr_spatial_entities.cpp, строка 294](../source/modules/dff4e47a2b4e69.html#f27)

Модификаторы `const`

Возвращает центр ограничивающего прямоугольника для объекта по этому адресу `index`.

<a id="entry-0e0693b52db02a"></a>

### `get_size(index: int) → Vector2`

[openxr_spatial_entities.cpp, строка 303](../source/modules/dff4e47a2b4e69.html#f28)

Модификаторы `const`

Возвращает размер ограничивающего прямоугольника для объекта по этому `index`.

## Реализация в исходниках

- [modules/openxr/extensions/spatial_entities/openxr_spatial_entities.cpp](../source/modules/dff4e47a2b4e69.html)
