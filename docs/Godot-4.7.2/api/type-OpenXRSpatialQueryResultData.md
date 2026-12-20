# OpenXRSpatialQueryResultData

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [OpenXRSpatialComponentData](type-OpenXRSpatialComponentData.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/openxr/doc_classes/OpenXRSpatialQueryResultData.xml)

Объект для хранения основных данных, полученных в результате запроса.

Объект для хранения основных данных результата запроса при вызове метода `OpenXRSpatialEntityExtension.query_snapshot`. Этот компонент всегда должен быть первым запрошенным компонентом.

**experimental** 

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-f6c9143c7ca638"></a>

### `get_capacity() → int`

[openxr_spatial_entities.h, строка 232](../source/modules/a58529b0adc484.html#f0)

Модификаторы `const`

Возвращает количество полученных объектов.

<a id="entry-73e997a8ab4eb4"></a>

### `get_entity_id(index: int) → int`

[openxr_spatial_entities.cpp, строка 564](../source/modules/dff4e47a2b4e69.html#f57)

Модификаторы `const`

Возвращает ID сущности (`XrSpatialEntityIdEXT`) для сущности по этому `index`.

<a id="entry-ea3a9acc00de37"></a>

### `get_entity_state(index: int) → int`

[openxr_spatial_entities.cpp, строка 574](../source/modules/dff4e47a2b4e69.html#f59)

Модификаторы `const`

Перечисление результата `OpenXRSpatialEntityTracker.EntityTrackingState`

Возвращает состояние сущности по этому адресу `index`.

## Реализация в исходниках

- [modules/openxr/extensions/spatial_entities/openxr_spatial_entities.cpp](../source/modules/dff4e47a2b4e69.html)
- [modules/openxr/extensions/spatial_entities/openxr_spatial_entities.h](../source/modules/a58529b0adc484.html)
