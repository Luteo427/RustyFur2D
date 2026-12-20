# MissingResource

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/MissingResource.xml)

Внутренний класс редактора, предназначенный для хранения данных нераспознанных ресурсов.

Это внутренний класс редактора, предназначенный для хранения данных ресурсов неизвестного типа (скорее всего, этот тип был предоставлен расширением, которое больше не загружено). Его нельзя вручную создать или поместить в сцену.
**Предупреждение:** Игнорируйте отсутствующие ресурсы, если вы не знаете, что делаете. Существующие свойства отсутствующего ресурса можно свободно изменять в коде, независимо от того, какой тип они должны иметь.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Свойства

<a id="entry-2d95a5841fac3b"></a>

### `original_class`

Тип `String` · Запись `set_original_class` · Чтение `get_original_class`

Имя класса, которым должен был быть этот ресурс (см. `Object.get_class`).

<a id="entry-64c635565321c5"></a>

### `recording_properties`

Тип `bool` · Запись `set_recording_properties` · Чтение `is_recording_properties`

Если установлено `true`, то новые свойства можно добавлять поверх существующих с помощью `Object.set`.

## Дополнительные методы в дампе Windows

<a id="entry-073fba8bf95dba"></a>

### `set_original_class(name: String) → void`

[missing_resource.cpp, строка 63](../source/core/7dbee4a0b9a075.html#f3)

Записывает значение свойства `original_class`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-15488afde5dc51"></a>

### `get_original_class() → String`

[missing_resource.cpp, строка 67](../source/core/7dbee4a0b9a075.html#f4)

Возвращает значение свойства `original_class`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-f87fd23f4bcb9b"></a>

### `set_recording_properties(enable: bool) → void`

[missing_resource.cpp, строка 71](../source/core/7dbee4a0b9a075.html#f5)

Записывает значение свойства `recording_properties`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-37b31e84e386c1"></a>

### `is_recording_properties() → bool`

[missing_resource.cpp, строка 75](../source/core/7dbee4a0b9a075.html#f6)

Возвращает значение свойства `recording_properties`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [core/io/missing_resource.cpp](../source/core/7dbee4a0b9a075.html)
