# OpenXRSpatialCapabilityConfigurationMicroQrCode

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [OpenXRSpatialCapabilityConfigurationBaseHeader](type-OpenXRSpatialCapabilityConfigurationBaseHeader.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/openxr/doc_classes/OpenXRSpatialCapabilityConfigurationMicroQrCode.xml)

Заголовок конфигурации для маркеров QR-кода.

Заголовок конфигурации для маркеров QR-кода. Передайте его методу `OpenXRSpatialEntityExtension.create_spatial_context`, чтобы создать пространственный контекст, способный обнаруживать маркеры QR-кода.

**experimental** 

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-7f762b90a6bf0a"></a>

### `get_enabled_components() → PackedInt64Array`

[openxr_spatial_marker_tracking.h, строка 65](../source/modules/e796f0f16078fe.html#f1)

Модификаторы `const`

Возвращает компоненты, включенные данной конфигурацией.
**Примечание:** Действительно только после использования данной конфигурации для создания пространственного контекста.

## Реализация в исходниках

- [modules/openxr/extensions/spatial_entities/openxr_spatial_marker_tracking.cpp](../source/modules/7b64acca11b87b.html)
- [modules/openxr/extensions/spatial_entities/openxr_spatial_marker_tracking.h](../source/modules/e796f0f16078fe.html)
