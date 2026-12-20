# VisualShaderNodeIntFunc

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [VisualShaderNode](type-VisualShaderNode.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/visual_shader/doc_classes/VisualShaderNodeIntFunc.xml)

Скалярная целочисленная функция, используемая в графе визуального шейдера.

Принять целочисленный скаляр (`x`) на входной порт и преобразовать его в соответствии с `function`.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Свойства

<a id="entry-8f23bf01f7726f"></a>

### `function`

Тип `int` · Запись `set_function` · Чтение `get_function` · Перечисление `VisualShaderNodeIntFunc.Function` · По умолчанию `2`

Функция, применяемая к скаляру.

## Константы и перечисления

<a id="entry-392b270b15c963"></a>

### `FUNC_ABS`

Значение `0` · Перечисление `Function`

Возвращает абсолютное значение параметра. Переводится в `abs(x)` на языке шейдеров Godot.

<a id="entry-5f396724a7c80f"></a>

### `FUNC_NEGATE`

Значение `1` · Перечисление `Function`

Отменяет `x` с помощью `-(x)`.

<a id="entry-35afc33cecb55a"></a>

### `FUNC_SIGN`

Значение `2` · Перечисление `Function`

Извлекает знак параметра. Переводится в `sign(x)` на языке шейдеров Godot.

<a id="entry-a514d6b120746e"></a>

### `FUNC_BITWISE_NOT`

Значение `3` · Перечисление `Function`

Возвращает результат побитовой операции `NOT` над целым числом. Переводится в `~a` на языке шейдеров Godot.

<a id="entry-cf29b8b51b50bd"></a>

### `FUNC_MAX`

Значение `4` · Перечисление `Function`

Представляет размер перечисления `Function`.

## Дополнительные методы в дампе Windows

<a id="entry-7c613a465a0d1b"></a>

### `set_function(func: enum::VisualShaderNodeIntFunc.Function) → void`

[visual_shader_nodes.cpp, строка 2895](../source/modules/da1c5bf4357422.html#f379)

Записывает значение свойства `function`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-1f863b6e391bd3"></a>

### `get_function() → enum::VisualShaderNodeIntFunc.Function`

[visual_shader_nodes.cpp, строка 2904](../source/modules/da1c5bf4357422.html#f380)

Возвращает значение свойства `function`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [modules/visual_shader/vs_nodes/visual_shader_nodes.cpp](../source/modules/da1c5bf4357422.html)
- [modules/visual_shader/vs_nodes/visual_shader_nodes.h](../source/modules/1efb68b592e96c.html)
