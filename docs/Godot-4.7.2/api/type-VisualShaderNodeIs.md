# VisualShaderNodeIs

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [VisualShaderNode](type-VisualShaderNode.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/visual_shader/doc_classes/VisualShaderNodeIs.xml)

Логический оператор сравнения, который будет использоваться в графе визуального шейдера.

Возвращает логический результат сравнения между `INF` или `NaN` и скалярным параметром.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Свойства

<a id="entry-8f23bf01f7726f"></a>

### `function`

Тип `int` · Запись `set_function` · Чтение `get_function` · Перечисление `VisualShaderNodeIs.Function` · По умолчанию `0`

Функция сравнения.

## Константы и перечисления

<a id="entry-3c818a9f22b706"></a>

### `FUNC_IS_INF`

Значение `0` · Перечисление `Function`

Сравнение с `INF` (Бесконечность).

<a id="entry-9c9aeaff63f02a"></a>

### `FUNC_IS_NAN`

Значение `1` · Перечисление `Function`

Сравнение с `NaN` (не число; указывает на недопустимые числовые результаты, такие как деление на ноль).

<a id="entry-cf29b8b51b50bd"></a>

### `FUNC_MAX`

Значение `2` · Перечисление `Function`

Представляет размер перечисления `Function`.

## Дополнительные методы в дампе Windows

<a id="entry-e92ab6bacc8eb8"></a>

### `set_function(func: enum::VisualShaderNodeIs.Function) → void`

[visual_shader_nodes.cpp, строка 7412](../source/modules/da1c5bf4357422.html#f922)

Записывает значение свойства `function`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-ca7d76e74e9572"></a>

### `get_function() → enum::VisualShaderNodeIs.Function`

[visual_shader_nodes.cpp, строка 7421](../source/modules/da1c5bf4357422.html#f923)

Возвращает значение свойства `function`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [modules/visual_shader/vs_nodes/visual_shader_nodes.cpp](../source/modules/da1c5bf4357422.html)
- [modules/visual_shader/vs_nodes/visual_shader_nodes.h](../source/modules/1efb68b592e96c.html)
