# OpenXRSpatialContextPersistenceConfig

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [OpenXRStructureBase](type-OpenXRStructureBase.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/openxr/doc_classes/OpenXRSpatialContextPersistenceConfig.xml)

Заголовок конфигурации для пространственного сохранения данных.

Заголовок конфигурации для пространственного сохранения данных. Передайте его в метод [OpenXRSpatialEntityExtension.create_spatial_context] в качестве следующего параметра, чтобы создать пространственный контекст с возможностями пространственного сохранения данных.

**experimental** 

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-59d5160e983317"></a>

### `add_persistence_context(persistence_context: RID) → void`

[openxr_spatial_anchor.cpp, строка 187](../source/modules/c1b8c64e18d735.html#f13)

Добавляет контекст постоянного хранения к этой конфигурации. Для создания действительной конфигурации необходимо добавить как минимум один контекст постоянного хранения. Создать контекст постоянного хранения можно, вызвав метод [OpenXRSpatialAnchorCapability.create_persistence_context].

<a id="entry-af277d56c3f022"></a>

### `get_persistence_contexts() → Array`

[openxr_spatial_anchor.cpp, строка 199](../source/modules/c1b8c64e18d735.html#f15)

Модификаторы `const`

Получает контекст(ы) персистентности (в виде [RID](type-RID.md)), полученный(е) методом `add_persistence_context`.

<a id="entry-7e67cd2aa44439"></a>

### `remove_persistence_context(persistence_context: RID) → void`

[openxr_spatial_anchor.cpp, строка 193](../source/modules/c1b8c64e18d735.html#f14)

Удаляет контекст постоянного хранения.

## Реализация в исходниках

- [modules/openxr/extensions/spatial_entities/openxr_spatial_anchor.cpp](../source/modules/c1b8c64e18d735.html)
