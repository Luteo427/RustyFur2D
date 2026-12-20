# VisualShaderNodeTransformFunc

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [VisualShaderNode](type-VisualShaderNode.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/visual_shader/doc_classes/VisualShaderNodeTransformFunc.xml)

Вычисляет функцию [Transform3D](type-Transform3D.md) в графе визуального шейдера.

Вычисляет обратную или транспонированную функцию для предоставленного [Transform3D](type-Transform3D.md).

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Свойства

<a id="entry-8f23bf01f7726f"></a>

### `function`

Тип `int` · Запись `set_function` · Чтение `get_function` · Перечисление `VisualShaderNodeTransformFunc.Function` · По умолчанию `0`

Функция, которую необходимо вычислить.

## Константы и перечисления

<a id="entry-35a75071c0f8ae"></a>

### `FUNC_INVERSE`

Значение `0` · Перечисление `Function`

Выполнить обратную инверсивную операцию над матрицей [Transform3D](type-Transform3D.md).

<a id="entry-b5fc15d57f360d"></a>

### `FUNC_TRANSPOSE`

Значение `1` · Перечисление `Function`

Выполнить операцию транспонирования матрицы [Transform3D](type-Transform3D.md).

<a id="entry-cf29b8b51b50bd"></a>

### `FUNC_MAX`

Значение `2` · Перечисление `Function`

Представляет размер перечисления `Function`.

## Дополнительные методы в дампе Windows

<a id="entry-cfa8548c8411b1"></a>

### `set_function(func: enum::VisualShaderNodeTransformFunc.Function) → void`

[visual_shader_nodes.cpp, строка 3371](../source/modules/da1c5bf4357422.html#f430)

Записывает значение свойства `function`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-47313d1d9b41bb"></a>

### `get_function() → enum::VisualShaderNodeTransformFunc.Function`

[visual_shader_nodes.cpp, строка 3380](../source/modules/da1c5bf4357422.html#f431)

Возвращает значение свойства `function`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [modules/visual_shader/vs_nodes/visual_shader_nodes.cpp](../source/modules/da1c5bf4357422.html)
- [modules/visual_shader/vs_nodes/visual_shader_nodes.h](../source/modules/1efb68b592e96c.html)
