# VisualShaderNodeUIntFunc

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [VisualShaderNode](type-VisualShaderNode.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/visual_shader/doc_classes/VisualShaderNodeUIntFunc.xml)

Беззнаковая скалярная целочисленная функция, используемая в графе визуального шейдера.

Принять беззнаковый целочисленный скаляр (`x`) на входной порт и преобразовать его в соответствии с `function`.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Свойства

<a id="entry-8f23bf01f7726f"></a>

### `function`

Тип `int` · Запись `set_function` · Чтение `get_function` · Перечисление `VisualShaderNodeUIntFunc.Function` · По умолчанию `0`

Функция, применяемая к скаляру.

## Константы и перечисления

<a id="entry-5f396724a7c80f"></a>

### `FUNC_NEGATE`

Значение `0` · Перечисление `Function`

Отменяет `x` с помощью `-(x)`.

<a id="entry-a514d6b120746e"></a>

### `FUNC_BITWISE_NOT`

Значение `1` · Перечисление `Function`

Возвращает результат побитовой операции `NOT` над целым числом. Переводится в `~a` на языке шейдеров Godot.

<a id="entry-cf29b8b51b50bd"></a>

### `FUNC_MAX`

Значение `2` · Перечисление `Function`

Представляет размер перечисления `Function`.

## Дополнительные методы в дампе Windows

<a id="entry-226a172c510d66"></a>

### `set_function(func: enum::VisualShaderNodeUIntFunc.Function) → void`

[visual_shader_nodes.cpp, строка 2970](../source/modules/da1c5bf4357422.html#f392)

Записывает значение свойства `function`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b55f7761d68d15"></a>

### `get_function() → enum::VisualShaderNodeUIntFunc.Function`

[visual_shader_nodes.cpp, строка 2979](../source/modules/da1c5bf4357422.html#f393)

Возвращает значение свойства `function`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [modules/visual_shader/vs_nodes/visual_shader_nodes.cpp](../source/modules/da1c5bf4357422.html)
- [modules/visual_shader/vs_nodes/visual_shader_nodes.h](../source/modules/1efb68b592e96c.html)
