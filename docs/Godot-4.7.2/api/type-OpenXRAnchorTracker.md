# OpenXRAnchorTracker

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [OpenXRSpatialEntityTracker](type-OpenXRSpatialEntityTracker.md) → [XRPositionalTracker](type-XRPositionalTracker.md) → [XRTracker](type-XRTracker.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/openxr/doc_classes/OpenXRAnchorTracker.xml)

Позиционный трекер для нашего расширения, устанавливающего привязки пространственных объектов.

Функция отслеживания положения для нашего расширения OpenXR для привязки пространственных объектов позволяет отслеживать заданное пользователем местоположение в реальном пространстве и сопоставлять его с нашим виртуальным пространством.

**experimental** 

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-b615a991b54ce0"></a>

### `has_uuid() → bool`

[openxr_spatial_anchor.cpp, строка 274](../source/modules/c1b8c64e18d735.html#f26)

Модификаторы `const`

Возвращает `true`, если задан ненулевой UUID.

## Свойства

<a id="entry-7c3de18aacbdcd"></a>

### `uuid`

Тип `String` · Запись `set_uuid` · Чтение `get_uuid` · По умолчанию `""`

UUID обеспечивал возможность постоянного использования привязки.

## Сигналы

<a id="entry-6fc793fd29e093"></a>

### `uuid_changed()`

Сообщение появляется при изменении UUID для данного якоря.

## Дополнительные методы в дампе Windows

<a id="entry-e4bef68dabd02b"></a>

### `set_uuid(uuid: String) → void`

[openxr_spatial_anchor.cpp, строка 288](../source/modules/c1b8c64e18d735.html#f28)

Записывает значение свойства `uuid`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-34db306c72d3be"></a>

### `get_uuid() → String`

[openxr_spatial_anchor.cpp, строка 284](../source/modules/c1b8c64e18d735.html#f27)

Возвращает значение свойства `uuid`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [modules/openxr/extensions/spatial_entities/openxr_spatial_anchor.cpp](../source/modules/c1b8c64e18d735.html)
