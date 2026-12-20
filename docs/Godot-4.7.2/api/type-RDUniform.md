# RDUniform

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/RDUniform.xml)

Униформа шейдера (используется [RenderingDevice](type-RenderingDevice.md)).

Этот объект используется [RenderingDevice](type-RenderingDevice.md).

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-82e5a50c1dc938"></a>

### `add_id(id: RID) → void`

Связывает заданный идентификатор с униформой. Данные, связанные с идентификатором, затем используются при передаче униформы в шейдер.

<a id="entry-f6eb79cc01b012"></a>

### `clear_ids() → void`

[rendering_device_binds.h, строка 484](../source/servers/6a6a3208b0af7c.html#f36)

Отменяет привязку всех идентификаторов, привязанных к униформе.

<a id="entry-81c57eb8b416f1"></a>

### `get_ids() → RID[]`

[rendering_device_binds.h, строка 485](../source/servers/6a6a3208b0af7c.html#f37)

Модификаторы `const`

Возвращает массив всех идентификаторов, привязанных в данный момент к униформе.

## Свойства

<a id="entry-0b2926595b9a0a"></a>

### `binding`

Тип `int` · Запись `set_binding` · Чтение `get_binding` · По умолчанию `0`

Привязка униформы.

<a id="entry-fe92efb05fb96a"></a>

### `uniform_type`

Тип `int` · Запись `set_uniform_type` · Чтение `get_uniform_type` · Перечисление `RenderingDevice.UniformType` · По умолчанию `3`

Тип данных униформы.

## Дополнительные методы в дампе Windows

<a id="entry-83e544f1747126"></a>

### `set_uniform_type(p_member: enum::RenderingDevice.UniformType) → void`

Записывает значение свойства `uniform_type`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d77a71a08bbb0a"></a>

### `get_uniform_type() → enum::RenderingDevice.UniformType`

Возвращает значение свойства `uniform_type`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-1c85974e4a6fa6"></a>

### `set_binding(p_member: int) → void`

Записывает значение свойства `binding`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d24fa29268223c"></a>

### `get_binding() → int`

Возвращает значение свойства `binding`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [servers/rendering/rendering_device_binds.h](../source/servers/6a6a3208b0af7c.html)
