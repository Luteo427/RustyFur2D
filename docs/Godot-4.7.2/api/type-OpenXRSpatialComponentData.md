# OpenXRSpatialComponentData

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/openxr/doc_classes/OpenXRSpatialComponentData.xml)

Объект для хранения данных о компонентах пространственных объектов OpenXR.

Объект для хранения данных о компонентах пространственных объектов OpenXR.

**experimental** 

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-4065e840a3d543"></a>

### `_get_component_type() → int`

Модификаторы `virtual const`

Возвращает тип компонента, для которого мы храним данные.

<a id="entry-e940df473c127a"></a>

### `_get_structure_data(next: int) → int`

Модификаторы `virtual`

Возвращает указатель на структурные данные, которые будут отправлены вместе с запросом на создание снимка. Этот указатель должен оставаться действительным до тех пор, пока существует данный объект.

<a id="entry-f5f1c0c385b097"></a>

### `_set_capacity(capacity: int) → void`

Модификаторы `virtual`

Задает ожидаемую емкость, определяемую системой запросов пространственных объектов. Буферы должны быть инициализированы правильным объемом памяти.

<a id="entry-aa80b5008c87ae"></a>

### `get_component_type() → int`

[openxr_spatial_entities.cpp, строка 244](../source/modules/dff4e47a2b4e69.html#f21)

Модификаторы `const`

Получает `XrSpatialComponentTypeEXT` из [OpenXRSpatialComponentData](type-OpenXRSpatialComponentData.md).

<a id="entry-487720b50161da"></a>

### `set_capacity(capacity: int) → void`

[openxr_spatial_entities.cpp, строка 235](../source/modules/dff4e47a2b4e69.html#f19)

Задает ожидаемую емкость, определяемую системой запросов пространственных объектов. Буферы должны быть инициализированы правильным объемом памяти.

## Реализация в исходниках

- [modules/openxr/extensions/spatial_entities/openxr_spatial_entities.cpp](../source/modules/dff4e47a2b4e69.html)
