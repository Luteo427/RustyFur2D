# VisualShaderNodeVectorBase

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [VisualShaderNode](type-VisualShaderNode.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/visual_shader/doc_classes/VisualShaderNodeVectorBase.xml)

Базовый тип для узлов, выполняющих векторные операции в графе визуального шейдера.

Это абстрактный класс. Смотрите производные типы для описания возможных операций.

core · Создание экземпляра через ClassDB отключено · Объект со счётчиком ссылок

## Свойства

<a id="entry-c748a2f1f7bbb4"></a>

### `op_type`

Тип `int` · Запись `set_op_type` · Чтение `get_op_type` · Перечисление `VisualShaderNodeVectorBase.OpType` · По умолчанию `1`

Векторный тип, над которым выполняется эта операция.

## Константы и перечисления

<a id="entry-e61bab30bbbc5d"></a>

### `OP_TYPE_VECTOR_2D`

Значение `0` · Перечисление `OpType`

Тип 2D-вектора.

<a id="entry-1d6084ab715596"></a>

### `OP_TYPE_VECTOR_3D`

Значение `1` · Перечисление `OpType`

Тип 3D-вектора.

<a id="entry-890a3a1469b264"></a>

### `OP_TYPE_VECTOR_4D`

Значение `2` · Перечисление `OpType`

Тип 4D-вектора.

<a id="entry-7e8c0544d027ed"></a>

### `OP_TYPE_MAX`

Значение `3` · Перечисление `OpType`

Представляет размер перечисления `OpType`.

## Дополнительные методы в дампе Windows

<a id="entry-7bfad0212c0c98"></a>

### `set_op_type(type: enum::VisualShaderNodeVectorBase.OpType) → void`

[visual_shader_nodes.cpp, строка 68](../source/modules/da1c5bf4357422.html#f2)

Записывает значение свойства `op_type`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-5ea7d41d42ac37"></a>

### `get_op_type() → enum::VisualShaderNodeVectorBase.OpType`

[visual_shader_nodes.cpp, строка 77](../source/modules/da1c5bf4357422.html#f3)

Возвращает значение свойства `op_type`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [modules/visual_shader/vs_nodes/visual_shader_nodes.cpp](../source/modules/da1c5bf4357422.html)
- [modules/visual_shader/vs_nodes/visual_shader_nodes.h](../source/modules/1efb68b592e96c.html)
