# MissingNode

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/MissingNode.xml)

Внутренний класс редактора, предназначенный для хранения данных нераспознанных узлов.

Это внутренний класс редактора, предназначенный для хранения данных узлов неизвестного типа (скорее всего, этот тип был предоставлен расширением, которое больше не загружено). Его нельзя вручную создать или поместить в сцену.
**Предупреждение:** Игнорируйте отсутствующие узлы, если вы не знаете, что делаете. Существующие свойства отсутствующего узла можно свободно изменять в коде, независимо от того, какой тип им предназначен.

core · Создание экземпляра через ClassDB доступно

## Свойства

<a id="entry-2d95a5841fac3b"></a>

### `original_class`

Тип `String` · Запись `set_original_class` · Чтение `get_original_class`

Имя класса, которым должен был быть этот узел (см. `Object.get_class`).

<a id="entry-dcd4f0471b1441"></a>

### `original_scene`

Тип `String` · Запись `set_original_scene` · Чтение `get_original_scene`

Возвращает путь к сцене, экземпляром которой изначально был этот узел.

<a id="entry-64c635565321c5"></a>

### `recording_properties`

Тип `bool` · Запись `set_recording_properties` · Чтение `is_recording_properties`

Если `true`, позволяет устанавливать новые свойства вместе с существующими. Если `false`, можно устанавливать только значения существующих свойств, и новые свойства не могут быть добавлены.

<a id="entry-f54e458ebf4f2c"></a>

### `recording_signals`

Тип `bool` · Запись `set_recording_signals` · Чтение `is_recording_signals`

Если `true`, разрешается подключение новых сигналов наряду с существующими. Если `false`, можно подключать только существующие сигналы, новые сигналы добавлять нельзя.

## Дополнительные методы в дампе Windows

<a id="entry-073fba8bf95dba"></a>

### `set_original_class(name: String) → void`

[missing_node.cpp, строка 74](../source/scene/2adbdbd5d8419d.html#f4)

Записывает значение свойства `original_class`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-15488afde5dc51"></a>

### `get_original_class() → String`

[missing_node.cpp, строка 78](../source/scene/2adbdbd5d8419d.html#f5)

Возвращает значение свойства `original_class`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-2153783b66d532"></a>

### `set_original_scene(name: String) → void`

[missing_node.cpp, строка 82](../source/scene/2adbdbd5d8419d.html#f6)

Записывает значение свойства `original_scene`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-7fd4d932857681"></a>

### `get_original_scene() → String`

[missing_node.cpp, строка 86](../source/scene/2adbdbd5d8419d.html#f7)

Возвращает значение свойства `original_scene`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-f87fd23f4bcb9b"></a>

### `set_recording_properties(enable: bool) → void`

[missing_node.cpp, строка 90](../source/scene/2adbdbd5d8419d.html#f8)

Записывает значение свойства `recording_properties`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-37b31e84e386c1"></a>

### `is_recording_properties() → bool`

[missing_node.cpp, строка 94](../source/scene/2adbdbd5d8419d.html#f9)

Возвращает значение свойства `recording_properties`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-f650af5988b12b"></a>

### `set_recording_signals(enable: bool) → void`

[missing_node.cpp, строка 98](../source/scene/2adbdbd5d8419d.html#f10)

Записывает значение свойства `recording_signals`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-02c78dfa935446"></a>

### `is_recording_signals() → bool`

[missing_node.cpp, строка 102](../source/scene/2adbdbd5d8419d.html#f11)

Возвращает значение свойства `recording_signals`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/main/missing_node.cpp](../source/scene/2adbdbd5d8419d.html)
