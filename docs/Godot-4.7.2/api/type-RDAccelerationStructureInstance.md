# RDAccelerationStructureInstance

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/RDAccelerationStructureInstance.xml)

Экземпляр структуры ускорения (используется [RenderingDevice](type-RenderingDevice.md)).

[RDAccelerationStructureInstance](type-RDAccelerationStructureInstance.md) описывает экземпляр структуры ускорения нижнего уровня (BLAS), используемой в методе `RenderingDevice.tlas_build`.

**experimental** 

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Свойства

<a id="entry-6d731111fc38d0"></a>

### `blas`

Тип `RID` · Запись `set_blas` · Чтение `get_blas` · По умолчанию `RID()`

BLAS, на который ссылается данный экземпляр. Если `null`, экземпляр рассматривается как заполнитель, но всё равно вносит вклад в `gl_InstanceIndex` в GLSL.

<a id="entry-f826edb6c33e8e"></a>

### `flags`

Тип `int` · Запись `set_flags` · Чтение `get_flags` · Перечисление `RenderingDevice.AccelerationStructureInstanceFlagBits` · Битовая маска `true` · По умолчанию `0`

Флаги для экземпляра.

<a id="entry-6a8abb9ebb3bd3"></a>

### `hit_sbt_range`

Тип `int` · Запись `set_hit_sbt_range` · Чтение `get_hit_sbt_range` · По умолчанию `0`

Диапазон таблицы привязки шейдеров попадания, используемый для этого экземпляра, выделен с помощью метода `RenderingDevice.hit_sbt_range_alloc`.

<a id="entry-70252e77b61c55"></a>

### `id`

Тип `int` · Запись `set_id` · Чтение `get_id` · По умолчанию `0`

Пользовательский ID идентификатор экземпляра, доступ к которому можно получить в GLSL с помощью `gl_InstanceCustomIndexEXT`.

<a id="entry-d23483d6c25951"></a>

### `mask`

Тип `int` · Запись `set_mask` · Чтение `get_mask` · По умолчанию `255`

Маска видимости используется для управления тем, какие лучи могут пересекать данный экземпляр.

<a id="entry-f0bebfaa0d43c8"></a>

### `transform`

Тип `Transform3D` · Запись `set_transform` · Чтение `get_transform` · По умолчанию `Transform3D(1, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0)`

Преобразование, примененное к указанному в данном случае объекту BLAS.

## Дополнительные методы в дампе Windows

<a id="entry-89876af8231a93"></a>

### `set_transform(p_member: Transform3D) → void`

Записывает значение свойства `transform`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-2b1767acf69fa4"></a>

### `get_transform() → Transform3D`

Возвращает значение свойства `transform`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-a69c39c507479c"></a>

### `set_id(p_member: int) → void`

Записывает значение свойства `id`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-915a315f0d7c98"></a>

### `get_id() → int`

Возвращает значение свойства `id`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-468eaed12b0bf8"></a>

### `set_mask(p_member: int) → void`

Записывает значение свойства `mask`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-50ac93dbd36c5c"></a>

### `get_mask() → int`

Возвращает значение свойства `mask`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-a4bb75ad1e3eee"></a>

### `set_hit_sbt_range(p_member: int) → void`

Записывает значение свойства `hit_sbt_range`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-9fee62d9e835d7"></a>

### `get_hit_sbt_range() → int`

Возвращает значение свойства `hit_sbt_range`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-3fd0a522bebd4d"></a>

### `set_flags(p_member: bitfield::RenderingDevice.AccelerationStructureInstanceFlagBits) → void`

Записывает значение свойства `flags`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-084d45a3d71108"></a>

### `get_flags() → bitfield::RenderingDevice.AccelerationStructureInstanceFlagBits`

Возвращает значение свойства `flags`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-36d8fe01a5b285"></a>

### `set_blas(p_member: RID) → void`

Записывает значение свойства `blas`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-3e01803382d39e"></a>

### `get_blas() → RID`

Возвращает значение свойства `blas`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [servers/rendering/rendering_device_binds.h](../source/servers/6a6a3208b0af7c.html)
