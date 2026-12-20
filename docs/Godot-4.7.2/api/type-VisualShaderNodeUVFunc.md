# VisualShaderNodeUVFunc

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [VisualShaderNode](type-VisualShaderNode.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/visual_shader/doc_classes/VisualShaderNodeUVFunc.xml)

Содержит функции для изменения координат текстуры (`uv`), которые будут использоваться в графе визуального шейдера.

UV-функции аналогичны функциям [Vector2](type-Vector2.md), но входной порт этого узла по умолчанию использует UV-значение шейдера.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Свойства

<a id="entry-8f23bf01f7726f"></a>

### `function`

Тип `int` · Запись `set_function` · Чтение `get_function` · Перечисление `VisualShaderNodeUVFunc.Function` · По умолчанию `0`

Функция, применяемая к координатам текстуры.

## Константы и перечисления

<a id="entry-9c3c255bf74755"></a>

### `FUNC_PANNING`

Значение `0` · Перечисление `Function`

Переводит `uv` с использованием значений `scale` и `offset` по следующей формуле: `uv = uv + offset * scale`. Порт `uv` по умолчанию подключен к встроенному `UV`.

<a id="entry-3213f0e63d9fd2"></a>

### `FUNC_SCALING`

Значение `1` · Перечисление `Function`

Масштабирует `uv` с помощью значений `scale` и `pivot` по следующей формуле: `uv = (uv - pivot) * scale + pivot`. Порт `uv` по умолчанию подключен к встроенному `UV`.

<a id="entry-cf29b8b51b50bd"></a>

### `FUNC_MAX`

Значение `2` · Перечисление `Function`

Представляет размер перечисления `Function`.

## Дополнительные методы в дампе Windows

<a id="entry-d43b3b44c16ad0"></a>

### `set_function(func: enum::VisualShaderNodeUVFunc.Function) → void`

[visual_shader_nodes.cpp, строка 3505](../source/modules/da1c5bf4357422.html#f445)

Записывает значение свойства `function`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a64c9e9c2a82d6"></a>

### `get_function() → enum::VisualShaderNodeUVFunc.Function`

[visual_shader_nodes.cpp, строка 3519](../source/modules/da1c5bf4357422.html#f446)

Возвращает значение свойства `function`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [modules/visual_shader/vs_nodes/visual_shader_nodes.cpp](../source/modules/da1c5bf4357422.html)
- [modules/visual_shader/vs_nodes/visual_shader_nodes.h](../source/modules/1efb68b592e96c.html)
