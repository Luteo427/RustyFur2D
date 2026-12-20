# EncodedObjectAsID

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/EncodedObjectAsID.xml)

Содержит ссылку на идентификатор экземпляра [Object](type-Object.md).

Служебный класс, который содержит ссылку на внутренний идентификатор экземпляра [Object](type-Object.md), как указано в `Object.get_instance_id`. Этот идентификатор затем можно использовать для извлечения экземпляра объекта с помощью `@GlobalScope.instance_from_id`.
Этот класс используется внутренне инспектором редактора и отладчиком скриптов, но также может использоваться в плагинах для передачи и отображения объектов в качестве их идентификаторов.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Свойства

<a id="entry-548726eb4ff466"></a>

### `object_id`

Тип `int` · Запись `set_object_id` · Чтение `get_object_id` · По умолчанию `0`

Идентификатор [Object](type-Object.md), хранящийся в этом экземпляре [EncodedObjectAsID](type-EncodedObjectAsID.md). Экземпляр объекта может быть получен с помощью `@GlobalScope.instance_from_id`.

## Дополнительные методы в дампе Windows

<a id="entry-8cd3f008387db3"></a>

### `set_object_id(id: int) → void`

[marshalls.cpp, строка 49](../source/core/d6943ae2d07076.html#f1)

Записывает значение свойства `object_id`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-f32cabae5eee27"></a>

### `get_object_id() → int`

[marshalls.cpp, строка 53](../source/core/d6943ae2d07076.html#f2)

Возвращает значение свойства `object_id`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [core/io/marshalls.cpp](../source/core/d6943ae2d07076.html)
