# OpenXRSpatialComponentMarkerList

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [OpenXRSpatialComponentData](type-OpenXRSpatialComponentData.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/openxr/doc_classes/OpenXRSpatialComponentMarkerList.xml)

Объект для хранения данных результатов поиска по маркерам запросов.

Объект для хранения данных результатов маркера запроса при вызове `OpenXRSpatialEntityExtension.query_snapshot`.

**experimental** 

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-cf7d95e6d8f7a2"></a>

### `get_marker_data(snapshot: RID, index: int) → Variant`

[openxr_spatial_marker_tracking.cpp, строка 369](../source/modules/7b64acca11b87b.html#f34)

Модификаторы `const`

Возвращает буфер типа [String](type-String.md) или [PackedByteArray](type-PackedByteArray.md) с данными для маркера по этому индексу `index`. Применимо только для маркеров QR-кодов.

<a id="entry-1e0a2960140fbb"></a>

### `get_marker_id(index: int) → int`

[openxr_spatial_marker_tracking.cpp, строка 363](../source/modules/7b64acca11b87b.html#f33)

Модификаторы `const`

Возвращает ID маркера по этому адресу `index`. Применимо только для маркеров Aruco или April Tag.

<a id="entry-f6e1168e16a708"></a>

### `get_marker_type(index: int) → int`

[openxr_spatial_marker_tracking.cpp, строка 339](../source/modules/7b64acca11b87b.html#f32)

Модификаторы `const`

Перечисление результата `OpenXRSpatialComponentMarkerList.MarkerType`

Возвращает тип маркера для маркера по этому адресу `index`.

## Константы и перечисления

<a id="entry-b982e88d44fa56"></a>

### `MARKER_TYPE_UNKNOWN`

Значение `0` · Перечисление `MarkerType`

Неизвестный или неуказанный тип маркера.

<a id="entry-ff03ab7e8590ed"></a>

### `MARKER_TYPE_QRCODE`

Значение `1` · Перечисление `MarkerType`

Маркер на основе QR-кода.

<a id="entry-e4087382f8c556"></a>

### `MARKER_TYPE_MICRO_QRCODE`

Значение `2` · Перечисление `MarkerType`

Маркер на основе микро-QR-кода.

<a id="entry-f96f43527d9ed3"></a>

### `MARKER_TYPE_ARUCO`

Значение `3` · Перечисление `MarkerType`

Маркер, основанный на коде Aruco.

<a id="entry-f6ab46362c81e7"></a>

### `MARKER_TYPE_APRIL_TAG`

Значение `4` · Перечисление `MarkerType`

Маркер основанный на April Tag.

<a id="entry-e77e4c0946b0db"></a>

### `MARKER_TYPE_MAX`

Значение `5` · Перечисление `MarkerType`

Максимальное значение для этого перечисления.

## Реализация в исходниках

- [modules/openxr/extensions/spatial_entities/openxr_spatial_marker_tracking.cpp](../source/modules/7b64acca11b87b.html)
