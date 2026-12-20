# OpenXRSpatialCapabilityConfigurationAruco

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [OpenXRSpatialCapabilityConfigurationBaseHeader](type-OpenXRSpatialCapabilityConfigurationBaseHeader.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/openxr/doc_classes/OpenXRSpatialCapabilityConfigurationAruco.xml)

Заголовок конфигурации для маркеров Aruco.

Заголовок конфигурации для маркеров Aruco. Передайте его методу `OpenXRSpatialEntityExtension.create_spatial_context`, чтобы создать пространственный контекст, способный обнаруживать маркеры Aruco.

**experimental** 

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-7f762b90a6bf0a"></a>

### `get_enabled_components() → PackedInt64Array`

[openxr_spatial_marker_tracking.h, строка 110](../source/modules/e796f0f16078fe.html#f2)

Модификаторы `const`

Возвращает компоненты, включенные данной конфигурацией.
**Примечание:** Действительно только после использования данной конфигурации для создания пространственного контекста.

## Свойства

<a id="entry-40f6cde42148a2"></a>

### `aruco_dict`

Тип `int` · Запись `set_aruco_dict` · Чтение `get_aruco_dict` · Перечисление `OpenXRSpatialCapabilityConfigurationAruco.ArucoDict` · По умолчанию `16`

Словарь для расшифровки маркеров Aruco.
**Примечание:** Его необходимо установить перед использованием этой конфигурации для создания пространственного контекста.

## Константы и перечисления

<a id="entry-00b523fe19359d"></a>

### `ARUCO_DICT_4X4_50`

Значение `1` · Перечисление `ArucoDict`

Словарь маркеров Aruco размером 4 на 4 пикселя с 50 идентификаторами.

<a id="entry-94fbd4e8ec1dff"></a>

### `ARUCO_DICT_4X4_100`

Значение `2` · Перечисление `ArucoDict`

Словарь маркеров Aruco размером 4 на 4 пикселя, содержащий 100 идентификаторов.

<a id="entry-8e04b0aa63a9a4"></a>

### `ARUCO_DICT_4X4_250`

Значение `3` · Перечисление `ArucoDict`

Маркерный словарь Aruco размером 4 на 4 пикселя с 250 идентификаторами.

<a id="entry-461fd72f6307a3"></a>

### `ARUCO_DICT_4X4_1000`

Значение `4` · Перечисление `ArucoDict`

Словарь маркеров Aruco размером 4 на 4 пикселя, содержащий 1000 идентификаторов.

<a id="entry-03ad7cdefbb61a"></a>

### `ARUCO_DICT_5X5_50`

Значение `5` · Перечисление `ArucoDict`

Словарь маркеров Aruco размером 5 на 5 пикселей с 50 идентификаторами.

<a id="entry-b43c86ea1f82e2"></a>

### `ARUCO_DICT_5X5_100`

Значение `6` · Перечисление `ArucoDict`

Словарь маркеров Aruco размером 5 на 5 пикселей, содержащий 100 идентификаторов.

<a id="entry-0be36f1148c2f2"></a>

### `ARUCO_DICT_5X5_250`

Значение `7` · Перечисление `ArucoDict`

Маркерный словарь Aruco размером 5 на 5 пикселей с 250 идентификаторами.

<a id="entry-7960bcf8f9a53b"></a>

### `ARUCO_DICT_5X5_1000`

Значение `8` · Перечисление `ArucoDict`

Маркерный словарь Aruco размером 5 на 5 пикселей, содержащий 1000 идентификаторов.

<a id="entry-3c2854bccf76ff"></a>

### `ARUCO_DICT_6X6_50`

Значение `9` · Перечисление `ArucoDict`

Маркерный словарь Aruco размером 6 на 6 пикселей с 50 идентификаторами.

<a id="entry-2c3647f7e1572c"></a>

### `ARUCO_DICT_6X6_100`

Значение `10` · Перечисление `ArucoDict`

Словарь маркеров Aruco размером 6 на 6 пикселей, содержащий 100 идентификаторов.

<a id="entry-764a331170175e"></a>

### `ARUCO_DICT_6X6_250`

Значение `11` · Перечисление `ArucoDict`

Маркерный словарь Aruco размером 6 на 6 пикселей с 250 идентификаторами.

<a id="entry-502f02a8a09c18"></a>

### `ARUCO_DICT_6X6_1000`

Значение `12` · Перечисление `ArucoDict`

Словарь маркеров Aruco размером 6 на 6 пикселей, содержащий 1000 идентификаторов.

<a id="entry-7abbe12d1e4240"></a>

### `ARUCO_DICT_7X7_50`

Значение `13` · Перечисление `ArucoDict`

Маркерный словарь Aruco размером 7 на 7 пикселей с 50 идентификаторами.

<a id="entry-09eb1b814f914d"></a>

### `ARUCO_DICT_7X7_100`

Значение `14` · Перечисление `ArucoDict`

Словарь маркеров Aruco размером 7 на 7 пикселей, содержащий 100 идентификаторов.

<a id="entry-e2c8817c7c7861"></a>

### `ARUCO_DICT_7X7_250`

Значение `15` · Перечисление `ArucoDict`

Маркерный словарь Aruco размером 7 на 7 пикселей с 250 идентификаторами.

<a id="entry-c0b24628f55bd6"></a>

### `ARUCO_DICT_7X7_1000`

Значение `16` · Перечисление `ArucoDict`

Словарь маркеров Aruco размером 7 на 7 пикселей, содержащий 1000 идентификаторов.

## Дополнительные методы в дампе Windows

<a id="entry-fbf10546796a39"></a>

### `set_aruco_dict(aruco_dict: enum::OpenXRSpatialCapabilityConfigurationAruco.ArucoDict) → void`

[openxr_spatial_marker_tracking.cpp, строка 201](../source/modules/7b64acca11b87b.html#f13)

Записывает значение свойства `aruco_dict`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-1ac2c61a477951"></a>

### `get_aruco_dict() → enum::OpenXRSpatialCapabilityConfigurationAruco.ArucoDict`

[openxr_spatial_marker_tracking.cpp, строка 209](../source/modules/7b64acca11b87b.html#f15)

Возвращает значение свойства `aruco_dict`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [modules/openxr/extensions/spatial_entities/openxr_spatial_marker_tracking.cpp](../source/modules/7b64acca11b87b.html)
- [modules/openxr/extensions/spatial_entities/openxr_spatial_marker_tracking.h](../source/modules/e796f0f16078fe.html)
