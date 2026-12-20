# VisualShaderNodeExpression

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [VisualShaderNodeGroupBase](type-VisualShaderNodeGroupBase.md) → [VisualShaderNodeResizableBase](type-VisualShaderNodeResizableBase.md) → [VisualShaderNode](type-VisualShaderNode.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/visual_shader/doc_classes/VisualShaderNodeExpression.xml)

Пользовательское выражение графа визуального шейдера, написанное на языке шейдеров Godot.

Пользовательское выражение Godot Shading Language с пользовательским числом входных и выходных портов.
Предоставленный код напрямую внедряется в соответствующую шейдерную функцию графа (`vertex`, `fragment` или `light`), поэтому его нельзя использовать для объявления функций, variationings, uniforms или глобальных констант. См. [VisualShaderNodeGlobalExpression](type-VisualShaderNodeGlobalExpression.md) для таких глобальных определений.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Свойства

<a id="entry-6359ad5ac4baf6"></a>

### `expression`

Тип `String` · Запись `set_expression` · Чтение `get_expression` · По умолчанию `""`

Выражение на языке шейдеров Godot, которое будет введено в начало соответствующей шейдерной функции графа (`vertex`, `fragment` или `light`) и, таким образом, не может использоваться для объявления функций, переменных, униформ или глобальных констант.

## Дополнительные методы в дампе Windows

<a id="entry-8f647dfdd313ff"></a>

### `set_expression(expression: String) → void`

[visual_shader.cpp, строка 5251](../source/modules/e5cf25a250a153.html#f273)

Записывает значение свойства `expression`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-feec78834f3c02"></a>

### `get_expression() → String`

[visual_shader.cpp, строка 5256](../source/modules/e5cf25a250a153.html#f274)

Возвращает значение свойства `expression`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [modules/visual_shader/visual_shader.cpp](../source/modules/e5cf25a250a153.html)
