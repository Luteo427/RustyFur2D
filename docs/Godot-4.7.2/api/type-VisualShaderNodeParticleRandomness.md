# VisualShaderNodeParticleRandomness

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [VisualShaderNode](type-VisualShaderNode.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/visual_shader/doc_classes/VisualShaderNodeParticleRandomness.xml)

Узел визуального шейдера для рандомизации значений частиц.

Узел случайности будет выводить псевдослучайные значения заданного типа на основе указанных минимальных и максимальных значений.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Свойства

<a id="entry-c748a2f1f7bbb4"></a>

### `op_type`

Тип `int` · Запись `set_op_type` · Чтение `get_op_type` · Перечисление `VisualShaderNodeParticleRandomness.OpType` · По умолчанию `0`

Тип операндов и возвращаемого значения.

## Константы и перечисления

<a id="entry-cceadaa93ebff8"></a>

### `OP_TYPE_SCALAR`

Значение `0` · Перечисление `OpType`

Скаляр с плавающей запятой.

<a id="entry-e61bab30bbbc5d"></a>

### `OP_TYPE_VECTOR_2D`

Значение `1` · Перечисление `OpType`

Тип 2D-вектора.

<a id="entry-1d6084ab715596"></a>

### `OP_TYPE_VECTOR_3D`

Значение `2` · Перечисление `OpType`

Тип 3D-вектора.

<a id="entry-890a3a1469b264"></a>

### `OP_TYPE_VECTOR_4D`

Значение `3` · Перечисление `OpType`

Тип 4D-вектора.

<a id="entry-7e8c0544d027ed"></a>

### `OP_TYPE_MAX`

Значение `4` · Перечисление `OpType`

Представляет размер перечисления `OpType`.

## Дополнительные методы в дампе Windows

<a id="entry-2873aea2f1db21"></a>

### `set_op_type(type: enum::VisualShaderNodeParticleRandomness.OpType) → void`

[visual_shader_particle_nodes.cpp, строка 1014](../source/modules/7a20c6972d9c7a.html#f95)

Записывает значение свойства `op_type`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-9f65df919033df"></a>

### `get_op_type() → enum::VisualShaderNodeParticleRandomness.OpType`

[visual_shader_particle_nodes.cpp, строка 1043](../source/modules/7a20c6972d9c7a.html#f96)

Возвращает значение свойства `op_type`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [modules/visual_shader/vs_nodes/visual_shader_particle_nodes.cpp](../source/modules/7a20c6972d9c7a.html)
- [modules/visual_shader/vs_nodes/visual_shader_particle_nodes.h](../source/modules/94e3353e40c7ab.html)
