# ResourceFormatSaver

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/ResourceFormatSaver.xml)

Сохраняет определенный тип ресурса в файл.

Движок может сохранять ресурсы, когда вы делаете это из редактора или когда вы используете синглтон [ResourceSaver](type-ResourceSaver.md). Это достигается благодаря нескольким [ResourceFormatSaver](type-ResourceFormatSaver.md), каждый из которых обрабатывает свой собственный формат и автоматически вызывается движком.
По умолчанию Godot сохраняет ресурсы как `.tres` (текстовый), `.res` (двоичный) или другой встроенный формат, но вы можете создать свой собственный формат, расширив этот класс. Обязательно соблюдайте задокументированные типы возвращаемых данных и значения. Вам следует дать ему глобальное имя класса с `class_name`, чтобы он был зарегистрирован. Как и встроенные ResourceFormatSavers, он будет вызываться автоматически при сохранении ресурсов его распознаваемого типа(ов). Вы также можете реализовать [ResourceFormatLoader](type-ResourceFormatLoader.md).

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-4bfcb904d8812c"></a>

### `_get_recognized_extensions(resource: Resource) → PackedStringArray`

Модификаторы `virtual const`

Возвращает список расширений, доступных для сохранения объекта ресурса, при условии, что он распознан (см. `_recognize`).

<a id="entry-963a9d5d9a531a"></a>

### `_recognize(resource: Resource) → bool`

Модификаторы `virtual const`

Возвращает, может ли данный объект ресурса быть сохранен этим хранителем.

<a id="entry-2230a43b87c788"></a>

### `_recognize_path(resource: Resource, path: String) → bool`

Модификаторы `virtual const`

Возвращает `true`, если этот сейвер обрабатывает заданный путь сохранения, и `false` в противном случае.
Если этот метод не реализован, поведение по умолчанию возвращает, находится ли расширение пути в пределах, предоставленных `_get_recognized_extensions`.

<a id="entry-e9ce120b36f407"></a>

### `_save(resource: Resource, path: String, flags: int) → int`

Модификаторы `virtual`

Перечисление результата `Error`

Сохраняет заданный объект ресурса в файле по адресу `path`. `flags` — это битовая маска, составленная из констант `ResourceSaver.SaverFlags`. 
Возвращает `OK` в случае успеха или константу `Error` в случае неудачи.

<a id="entry-8d8fada821ec7e"></a>

### `_set_uid(path: String, uid: int) → int`

Модификаторы `virtual`

Перечисление результата `Error`

Устанавливает новый UID для ресурса по указанному `path`. Возвращает `OK` в случае успеха или константу `Error` в случае неудачи.

## Реализация в исходниках

- [core/io/resource_saver.cpp](../source/core/d2b1dac704449d.html)
- [core/io/resource_saver.h](../source/core/e52699d9fce34a.html)
