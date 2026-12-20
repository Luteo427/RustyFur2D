# OpenXRSpatialComponentPlaneSemanticLabelList

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [OpenXRSpatialComponentData](type-OpenXRSpatialComponentData.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/openxr/doc_classes/OpenXRSpatialComponentPlaneSemanticLabelList.xml)

Объект для хранения данных результатов семантических меток плоскости запросов.

Объект для хранения данных результатов семантической метки плоскости запросов при вызове `OpenXRSpatialEntityExtension.query_snapshot`.

**experimental** 

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-43dc4c162415a9"></a>

### `get_plane_semantic_label(index: int) → int`

[openxr_spatial_plane_tracking.cpp, строка 257](../source/modules/11a343b979f6b4.html#f23)

Модификаторы `const`

Перечисление результата `OpenXRSpatialComponentPlaneSemanticLabelList.PlaneSemanticLabel`

Возвращает семантическую метку плоскости для родительского объекта по этому адресу `index`.

## Константы и перечисления

<a id="entry-190c4c2c9f8b96"></a>

### `PLANE_SEMANTIC_LABEL_UNCATEGORIZED`

Значение `1` · Перечисление `PlaneSemanticLabel`

Некатегоризированная плоскость.

<a id="entry-c189b5822dee6f"></a>

### `PLANE_SEMANTIC_LABEL_FLOOR`

Значение `2` · Перечисление `PlaneSemanticLabel`

Плоскость представляет собой пол.

<a id="entry-3bcbb8c561bdc7"></a>

### `PLANE_SEMANTIC_LABEL_WALL`

Значение `3` · Перечисление `PlaneSemanticLabel`

Плоскость представляет собой стену.

<a id="entry-5a3b708c134ea7"></a>

### `PLANE_SEMANTIC_LABEL_CEILING`

Значение `4` · Перечисление `PlaneSemanticLabel`

Плоскость представляет собой потолок.

<a id="entry-463b3263b1dbf1"></a>

### `PLANE_SEMANTIC_LABEL_TABLE`

Значение `5` · Перечисление `PlaneSemanticLabel`

Плоскость представляет собой поверхность стола.

## Реализация в исходниках

- [modules/openxr/extensions/spatial_entities/openxr_spatial_plane_tracking.cpp](../source/modules/11a343b979f6b4.html)
