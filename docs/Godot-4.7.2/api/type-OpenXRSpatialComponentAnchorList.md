# OpenXRSpatialComponentAnchorList

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [OpenXRSpatialComponentData](type-OpenXRSpatialComponentData.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/openxr/doc_classes/OpenXRSpatialComponentAnchorList.xml)

Объект для хранения данных результатов привязки запроса.

Объект для хранения данных результатов привязки запроса при вызове `OpenXRSpatialEntityExtension.query_snapshot`.

**experimental** 

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-966f67826dfc65"></a>

### `get_entity_pose(index: int) → Transform3D`

[openxr_spatial_anchor.cpp, строка 118](../source/modules/c1b8c64e18d735.html#f8)

Модификаторы `const`

Возвращает преобразование для объекта по этому `index`.

## Реализация в исходниках

- [modules/openxr/extensions/spatial_entities/openxr_spatial_anchor.cpp](../source/modules/c1b8c64e18d735.html)
