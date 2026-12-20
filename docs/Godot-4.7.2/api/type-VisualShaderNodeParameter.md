# VisualShaderNodeParameter

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [VisualShaderNode](type-VisualShaderNode.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/visual_shader/doc_classes/VisualShaderNodeParameter.xml)

Базовый тип для параметров в графе визуального шейдера.

Параметр представляет собой переменную в шейдере, которая задается извне, т. е. из [ShaderMaterial](type-ShaderMaterial.md). Параметры представлены как свойства в [ShaderMaterial](type-ShaderMaterial.md) и могут быть назначены из Инспектора или из скрипта.

core · Создание экземпляра через ClassDB отключено · Объект со счётчиком ссылок

## Свойства

<a id="entry-e575a3e68ffb74"></a>

### `instance_index`

Тип `int` · Запись `set_instance_index` · Чтение `get_instance_index` · По умолчанию `0`

Индекс в диапазоне 0-15, используемый для предотвращения конфликтов при применении шейдера к нескольким материалам.

<a id="entry-2d87693710d98f"></a>

### `parameter_name`

Тип `String` · Запись `set_parameter_name` · Чтение `get_parameter_name` · По умолчанию `""`

Имя параметра, по которому к нему можно получить доступ через свойства [ShaderMaterial](type-ShaderMaterial.md).

<a id="entry-a5a148b562a4d4"></a>

### `qualifier`

Тип `int` · Запись `set_qualifier` · Чтение `get_qualifier` · Перечисление `VisualShaderNodeParameter.Qualifier` · По умолчанию `0`

Определяет область действия параметра.

## Константы и перечисления

<a id="entry-17e115b3175bc6"></a>

### `QUAL_NONE`

Значение `0` · Перечисление `Qualifier`

Параметр будет привязан к [ShaderMaterial](type-ShaderMaterial.md) с помощью этого шейдера.

<a id="entry-37c6c3cf2a6a31"></a>

### `QUAL_GLOBAL`

Значение `1` · Перечисление `Qualifier`

Параметр будет использовать глобальное значение, определенное в настройках проекта.

<a id="entry-c43b9193bb630c"></a>

### `QUAL_INSTANCE`

Значение `2` · Перечисление `Qualifier`

Параметр будет привязан к узлу с прикрепленным [ShaderMaterial](type-ShaderMaterial.md) с помощью этого шейдера.

<a id="entry-6f78b92e7e2d3f"></a>

### `QUAL_INSTANCE_INDEX`

Значение `3` · Перечисление `Qualifier`

Параметр будет привязан к узлу с прикрепленным [ShaderMaterial](type-ShaderMaterial.md) с помощью этого шейдера. Позволяет установить свойство `instance_index`.

<a id="entry-42efcafe8a1caa"></a>

### `QUAL_MAX`

Значение `4` · Перечисление `Qualifier`

Представляет размер перечисления `Qualifier`.

## Дополнительные методы в дампе Windows

<a id="entry-29888c91d45f17"></a>

### `set_parameter_name(name: String) → void`

[visual_shader.cpp, строка 4412](../source/modules/e5cf25a250a153.html#f194)

Записывает значение свойства `parameter_name`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-40161dc4e42607"></a>

### `get_parameter_name() → String`

[visual_shader.cpp, строка 4418](../source/modules/e5cf25a250a153.html#f195)

Возвращает значение свойства `parameter_name`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-b496c812528601"></a>

### `set_qualifier(qualifier: enum::VisualShaderNodeParameter.Qualifier) → void`

[visual_shader.cpp, строка 4422](../source/modules/e5cf25a250a153.html#f196)

Записывает значение свойства `qualifier`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-2511073b37e3af"></a>

### `get_qualifier() → enum::VisualShaderNodeParameter.Qualifier`

[visual_shader.cpp, строка 4431](../source/modules/e5cf25a250a153.html#f197)

Возвращает значение свойства `qualifier`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-b460e46d0b409e"></a>

### `set_instance_index(instance_index: int) → void`

[visual_shader.cpp, строка 4435](../source/modules/e5cf25a250a153.html#f198)

Записывает значение свойства `instance_index`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-141db6577e74a1"></a>

### `get_instance_index() → int`

[visual_shader.cpp, строка 4441](../source/modules/e5cf25a250a153.html#f199)

Возвращает значение свойства `instance_index`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [modules/visual_shader/visual_shader.cpp](../source/modules/e5cf25a250a153.html)
- [modules/visual_shader/visual_shader.h](../source/modules/d97ec04b4ad085.html)
