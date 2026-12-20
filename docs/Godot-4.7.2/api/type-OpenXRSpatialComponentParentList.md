# OpenXRSpatialComponentParentList

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [OpenXRSpatialComponentData](type-OpenXRSpatialComponentData.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/openxr/doc_classes/OpenXRSpatialComponentParentList.xml)

Объект для хранения данных результатов родительского запроса.

Объект для хранения данных результатов родительского запроса при вызове метода `OpenXRSpatialEntityExtension.query_snapshot`.

**experimental** 

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-372e7b68287c70"></a>

### `get_parent(index: int) → RID`

[openxr_spatial_entities.cpp, строка 379](../source/modules/dff4e47a2b4e69.html#f39)

Модификаторы `const`

Возвращает RID родительского объекта по этому адресу `index`.

## Реализация в исходниках

- [modules/openxr/extensions/spatial_entities/openxr_spatial_entities.cpp](../source/modules/dff4e47a2b4e69.html)
