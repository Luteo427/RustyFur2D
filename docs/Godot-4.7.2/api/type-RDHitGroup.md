# RDHitGroup

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/RDHitGroup.xml)

Группа попаданий (используется [RenderingDevice](type-RenderingDevice.md)).

Определяет группу попаданий для использования с `RenderingDevice.raytracing_pipeline_create`.
Группа попаданий объединяет шейдеры, которые выполняются при пересечении луча с геометрией. Она может включать шейдер ближайшего попадания, шейдер любого попадания и шейдер пересечения.
При заполнении таблиц привязки шейдеров попаданий с помощью `RenderingDevice.hit_sbt_range_update` группы попаданий ссылаются по индексу.

**experimental** 

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Свойства

<a id="entry-854eb933b0931a"></a>

### `any_hit_shader`

Тип `RDPipelineShader` · Запись `set_any_hit_shader` · Чтение `get_any_hit_shader`

Шейдер для каждого попадания в данной группе попаданий. Выполняется для каждого потенциального пересечения. Может быть `null`.

<a id="entry-b0d4f6d237ad82"></a>

### `closest_hit_shader`

Тип `RDPipelineShader` · Запись `set_closest_hit_shader` · Чтение `get_closest_hit_shader`

Шейдер ближайшего попадания для этой группы попаданий. Выполняется для ближайшего пересечения. Может быть `null`.

<a id="entry-6b884a64ab24de"></a>

### `intersection_shader`

Тип `RDPipelineShader` · Запись `set_intersection_shader` · Чтение `get_intersection_shader`

Шейдер пересечения для этой группы попаданий. Требуется для нетреугольной геометрии. При использовании для треугольной геометрии должен быть равен `null`.

## Дополнительные методы в дампе Windows

<a id="entry-c7e0265d34842e"></a>

### `set_closest_hit_shader(p_member: RDPipelineShader) → void`

[rendering_device_binds.h, строка 840](../source/servers/6a6a3208b0af7c.html#f64)

Записывает значение свойства `closest_hit_shader`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-71af375b7de972"></a>

### `get_closest_hit_shader() → RDPipelineShader`

[rendering_device_binds.h, строка 844](../source/servers/6a6a3208b0af7c.html#f65)

Возвращает значение свойства `closest_hit_shader`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-52dd8da2dfe6dd"></a>

### `set_any_hit_shader(p_member: RDPipelineShader) → void`

[rendering_device_binds.h, строка 848](../source/servers/6a6a3208b0af7c.html#f66)

Записывает значение свойства `any_hit_shader`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-edb554b1765d03"></a>

### `get_any_hit_shader() → RDPipelineShader`

[rendering_device_binds.h, строка 852](../source/servers/6a6a3208b0af7c.html#f67)

Возвращает значение свойства `any_hit_shader`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-07c807449ef86e"></a>

### `set_intersection_shader(p_member: RDPipelineShader) → void`

[rendering_device_binds.h, строка 856](../source/servers/6a6a3208b0af7c.html#f68)

Записывает значение свойства `intersection_shader`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-111c29a96aeeae"></a>

### `get_intersection_shader() → RDPipelineShader`

[rendering_device_binds.h, строка 860](../source/servers/6a6a3208b0af7c.html#f69)

Возвращает значение свойства `intersection_shader`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [servers/rendering/rendering_device_binds.h](../source/servers/6a6a3208b0af7c.html)
