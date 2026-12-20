# OpenXRSpatialCapabilityConfigurationBaseHeader

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/openxr/doc_classes/OpenXRSpatialCapabilityConfigurationBaseHeader.xml)

Базовый класс-оболочка для заголовков конфигурации пространственных возможностей OpenXR.

Базовый класс-оболочка для заголовков конфигурации пространственных возможностей OpenXR. Этот класс необходимо реализовать для каждой структуры конфигурации возможностей, используемой в системе пространственных сущностей OpenXR.

**experimental** 

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-d33bb2904896ac"></a>

### `_get_configuration() → int`

Модификаторы `virtual`

Возвращает указатель (закодированный как `int64_t`) на структуру, содержащую данные конфигурации пространственных возможностей. Память для этой структуры должна оставаться доступной до тех пор, пока этот объект существует.

<a id="entry-729001185aa9a0"></a>

### `_has_valid_configuration() → bool`

Модификаторы `virtual const`

Возвращает `true`, если этот объект содержит допустимую конфигурацию, которую можно получить при вызове `_get_configuration`.

<a id="entry-8324864b3bb656"></a>

### `get_configuration() → int`

[openxr_spatial_entities.cpp, строка 67](../source/modules/dff4e47a2b4e69.html#f3)

Получает указатель на структуру `XrSpatialCapabilityConfigurationBaseHeaderEXT`.
**Примечание:** Этот метод предназначен для использования из расширений GDExtensions.

<a id="entry-d85580032846f7"></a>

### `has_valid_configuration() → bool`

[openxr_spatial_entities.cpp, строка 52](../source/modules/dff4e47a2b4e69.html#f1)

Модификаторы `const`

Возвращает `true`, если этот объект содержит допустимую конфигурацию, которую можно использовать при вызове `OpenXRSpatialEntityExtension.create_spatial_context`.

## Реализация в исходниках

- [modules/openxr/extensions/spatial_entities/openxr_spatial_entities.cpp](../source/modules/dff4e47a2b4e69.html)
