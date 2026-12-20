# OpenXRSpatialCapabilityConfigurationAprilTag

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [OpenXRSpatialCapabilityConfigurationBaseHeader](type-OpenXRSpatialCapabilityConfigurationBaseHeader.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/openxr/doc_classes/OpenXRSpatialCapabilityConfigurationAprilTag.xml)

Заголовок конфигурации для маркеров тегов April.

Заголовок конфигурации для маркеров тегов апреля. Передайте его методу `OpenXRSpatialEntityExtension.create_spatial_context`, чтобы создать пространственный контекст, способный обнаруживать теги апреля.

**experimental** 

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-7f762b90a6bf0a"></a>

### `get_enabled_components() → PackedInt64Array`

[openxr_spatial_marker_tracking.h, строка 148](../source/modules/e796f0f16078fe.html#f3)

Модификаторы `const`

Возвращает компоненты, включенные данной конфигурацией.
**Примечание:** Действительно только после использования данной конфигурации для создания пространственного контекста.

## Свойства

<a id="entry-452f116a4854ea"></a>

### `april_dict`

Тип `int` · Запись `set_april_dict` · Чтение `get_april_dict` · Перечисление `OpenXRSpatialCapabilityConfigurationAprilTag.AprilTagDict` · По умолчанию `4`

Словарь для расшифровки тегов апреля.
**Примечание:** Этот параметр необходимо установить перед использованием данной конфигурации для создания пространственного контекста.

## Константы и перечисления

<a id="entry-ca45e179c33fed"></a>

### `APRIL_TAG_DICT_16H5`

Значение `1` · Перечисление `AprilTagDict`

4 на 4 бита, минимальное расстояние Хэмминга между любыми двумя кодами = 5, 30 кодов.

<a id="entry-52be52e591e7bf"></a>

### `APRIL_TAG_DICT_25H9`

Значение `2` · Перечисление `AprilTagDict`

5 на 5 бит, минимальное расстояние Хэмминга между любыми двумя кодами = 9,35 кодов.

<a id="entry-16599f312df4ae"></a>

### `APRIL_TAG_DICT_36H10`

Значение `3` · Перечисление `AprilTagDict`

6 на 6 бит, минимальное расстояние Хэмминга между любыми двумя кодами = 10, 2320 кодов.

<a id="entry-a52c9ec4b280cc"></a>

### `APRIL_TAG_DICT_36H11`

Значение `4` · Перечисление `AprilTagDict`

6 на 6 бит, минимальное расстояние Хэмминга между любыми двумя кодами = 11, 587 кодов.

## Дополнительные методы в дампе Windows

<a id="entry-6c218d17387e5a"></a>

### `set_april_dict(april_dict: enum::OpenXRSpatialCapabilityConfigurationAprilTag.AprilTagDict) → void`

[openxr_spatial_marker_tracking.cpp, строка 281](../source/modules/7b64acca11b87b.html#f23)

Записывает значение свойства `april_dict`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-07693599c783f4"></a>

### `get_april_dict() → enum::OpenXRSpatialCapabilityConfigurationAprilTag.AprilTagDict`

[openxr_spatial_marker_tracking.cpp, строка 289](../source/modules/7b64acca11b87b.html#f25)

Возвращает значение свойства `april_dict`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [modules/openxr/extensions/spatial_entities/openxr_spatial_marker_tracking.cpp](../source/modules/7b64acca11b87b.html)
- [modules/openxr/extensions/spatial_entities/openxr_spatial_marker_tracking.h](../source/modules/e796f0f16078fe.html)
