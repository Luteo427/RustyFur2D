# ResourceUID

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/ResourceUID.xml)

Синглтон, управляющий уникальными идентификаторами всех ресурсов в проекте.

UID ресурсов (Уникальные Идентификаторы) позволяют движку сохранять ссылки между ресурсами нетронутыми, даже если файлы переименованы или перемещены. К ним можно получить доступ с помощью `uid://`.
[ResourceUID](type-ResourceUID.md) отслеживает все зарегистрированные UID ресурсов в проекте, генерирует новые UID и преобразует их между строковыми и целочисленными представлениями.

core · Создание экземпляра через ClassDB отключено

## Методы

<a id="entry-76b04c352965df"></a>

### `add_id(id: int, path: String) → void`

[resource_uid.cpp, строка 162](../source/core/af16e4cbbe6d29.html#f6)

Добавляет новое значение UID, которое сопоставляется с указанным путем ресурса.
Выполняется с ошибкой, если UID уже существует, поэтому обязательно проверьте `has_id` заранее или используйте вместо него `set_id`.

<a id="entry-5e9dc5449a6663"></a>

### `create_id() → int`

[resource_uid.cpp, строка 113](../source/core/af16e4cbbe6d29.html#f3)

Генерирует случайный UID ресурса, который гарантированно будет уникальным в списке загруженных в данный момент UID.
Чтобы зарегистрировать этот UID, необходимо вызвать `add_id` или `set_id`.

<a id="entry-a325c6b2c42d5b"></a>

### `create_id_for_path(path: String) → int`

[resource_uid.cpp, строка 134](../source/core/af16e4cbbe6d29.html#f4)

Как и `create_id`, но UID заполняется предоставленным `path` и именем проекта. UID сгенерированные для этого пути, всегда будут одинаковыми в текущем проекте.

<a id="entry-feb6a9c8f865ab"></a>

### `ensure_path(path_or_uid: String) → String`

[resource_uid.cpp, строка 252](../source/core/af16e4cbbe6d29.html#f13)

Модификаторы `static`

Возвращает путь, при необходимости преобразуя `path_or_uid`. В случае предоставления недопустимого UID возвращает пустую строку.

<a id="entry-79fd8551cd2224"></a>

### `get_id_path(id: int) → String`

[resource_uid.cpp, строка 195](../source/core/af16e4cbbe6d29.html#f8)

Модификаторы `const`

Возвращает путь, на который ссылается заданное значение UID.
Выполняется с ошибкой, если UID не существует, поэтому обязательно проверьте `has_id` заранее.

<a id="entry-e5ce8185b51887"></a>

### `has_id(id: int) → bool`

[resource_uid.cpp, строка 157](../source/core/af16e4cbbe6d29.html#f5)

Модификаторы `const`

Возвращает, известно ли кэшу заданное значение UID.

<a id="entry-0d0c076aa7ee77"></a>

### `id_to_text(id: int) → String`

[resource_uid.cpp, строка 55](../source/core/af16e4cbbe6d29.html#f1)

Модификаторы `const`

Преобразует заданный UID в строковое значение `uid://`.

<a id="entry-366294bd415066"></a>

### `path_to_uid(path: String) → String`

[resource_uid.cpp, строка 243](../source/core/af16e4cbbe6d29.html#f12)

Модификаторы `static`

Преобразует предоставленный ресурс `path` в UID. Возвращает неизмененный путь, если у него нет связанного UID.

<a id="entry-788a0dfcca0b0c"></a>

### `remove_id(id: int) → void`

[resource_uid.cpp, строка 230](../source/core/af16e4cbbe6d29.html#f10)

Удаляет загруженное значение UID из кэша.
Выдает ошибку, если UID не существует, поэтому обязательно проверьте `has_id` заранее.

<a id="entry-e772a5494729e0"></a>

### `set_id(id: int, path: String) → void`

[resource_uid.cpp, строка 176](../source/core/af16e4cbbe6d29.html#f7)

Обновляет путь к ресурсу существующего UID.
Выполняется с ошибкой, если UID не существует, поэтому обязательно проверьте `has_id` заранее или используйте вместо него `add_id`.

<a id="entry-2fbcc1e37f18e2"></a>

### `text_to_id(text_id: String) → int`

[resource_uid.cpp, строка 92](../source/core/af16e4cbbe6d29.html#f2)

Модификаторы `const`

Извлекает значение UID из заданной строки `uid://`.

<a id="entry-02cd5e13ce177b"></a>

### `uid_to_path(uid: String) → String`

[resource_uid.cpp, строка 239](../source/core/af16e4cbbe6d29.html#f11)

Модификаторы `static`

Преобразует предоставленный `uid` в путь. Выводит ошибку, если UID недействителен.

## Константы и перечисления

<a id="entry-89178f7e7a3332"></a>

### `INVALID_ID`

Значение `-1`

Значение, которое следует использовать для недопустимого UID, например, если ресурс не удалось загрузить. 
Его текстовое представление — `uid://<invalid>`.

## Реализация в исходниках

- [core/io/resource_uid.cpp](../source/core/af16e4cbbe6d29.html)
- [core/io/resource_uid.h](../source/core/631c2e26fac024.html)
