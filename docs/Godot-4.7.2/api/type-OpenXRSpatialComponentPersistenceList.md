# OpenXRSpatialComponentPersistenceList

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [OpenXRSpatialComponentData](type-OpenXRSpatialComponentData.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/openxr/doc_classes/OpenXRSpatialComponentPersistenceList.xml)

Объект для хранения данных о результатах запроса.

Объект для хранения данных о результатах запроса при вызове метода `OpenXRSpatialEntityExtension.query_snapshot`.

**experimental** 

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-9cddea69a6f921"></a>

### `get_persistent_state(index: int) → int`

[openxr_spatial_anchor.cpp, строка 246](../source/modules/c1b8c64e18d735.html#f22)

Модификаторы `const`

Возвращает постоянное состояние (`XrSpatialPersistenceStateEXT`) для сущности по этому `index`.

<a id="entry-eae186d13855d2"></a>

### `get_persistent_uuid(index: int) → String`

[openxr_spatial_anchor.cpp, строка 234](../source/modules/c1b8c64e18d735.html#f20)

Модификаторы `const`

Возвращает постоянный UUID для сущности по этому адресу `index`.

## Реализация в исходниках

- [modules/openxr/extensions/spatial_entities/openxr_spatial_anchor.cpp](../source/modules/c1b8c64e18d735.html)
