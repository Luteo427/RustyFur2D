# RDShaderSource

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/RDShaderSource.xml)

Исходный код шейдера (используется [RenderingDevice](type-RenderingDevice.md)).

Исходный код шейдера в текстовой форме.
См. также [RDShaderFile](type-RDShaderFile.md). [RDShaderSource](type-RDShaderSource.md) предназначен только для использования с API [RenderingDevice](type-RenderingDevice.md). Его не следует путать с собственным ресурсом Godot [Shader](type-Shader.md), который различные узлы Godot используют для высокоуровневого программирования шейдеров.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-1c1d4a71c3d479"></a>

### `get_stage_source(stage: int) → String`

[rendering_device_binds.h, строка 254](../source/servers/6a6a3208b0af7c.html#f14)

Модификаторы `const`

Аргумент `stage` · Перечисление `RenderingDevice.ShaderStage`

Возвращает исходный код для указанного шейдера `stage`. Эквивалентно получению одного из `source_compute`, `source_fragment`, `source_tesselation_control`, `source_tesselation_evaluation` или `source_vertex`.

<a id="entry-c289f7e1a15f52"></a>

### `set_stage_source(stage: int, source: String) → void`

[rendering_device_binds.h, строка 249](../source/servers/6a6a3208b0af7c.html#f13)

Аргумент `stage` · Перечисление `RenderingDevice.ShaderStage`

Устанавливает код `source` для указанного шейдера `stage`. Эквивалентно установке одного из `source_compute`, `source_fragment`, `source_tesselation_control`, `source_tesselation_evaluation` или `source_vertex`.
**Примечание:** Если вы устанавливаете исходный код вычислительного шейдера, используя этот метод напрямую, не забудьте удалить специфичную для Godot подсказку `#[compute]`.

## Свойства

<a id="entry-c9a4de030c8507"></a>

### `language`

Тип `int` · Запись `set_language` · Чтение `get_language` · Перечисление `RenderingDevice.ShaderLanguage` · По умолчанию `0`

Язык, на котором написан шейдер.

<a id="entry-b3562e14ffc200"></a>

### `source_any_hit`

Тип `String` · Запись `set_stage_source` · Чтение `get_stage_source` · По умолчанию `""`

Исходный код этапа обработки любого попадания шейдера.

<a id="entry-80e9b051663e56"></a>

### `source_closest_hit`

Тип `String` · Запись `set_stage_source` · Чтение `get_stage_source` · По умолчанию `""`

Исходный код этапа ближайшего попадания в шейдере.

<a id="entry-dc65b8eea97d65"></a>

### `source_compute`

Тип `String` · Запись `set_stage_source` · Чтение `get_stage_source` · По умолчанию `""`

Исходный код для этапа вычислений (compute) шейдера.

<a id="entry-aaf19c9d6bf544"></a>

### `source_fragment`

Тип `String` · Запись `set_stage_source` · Чтение `get_stage_source` · По умолчанию `""`

Исходный код для фрагментной стадии шейдера.

<a id="entry-9ea92f57527484"></a>

### `source_intersection`

Тип `String` · Запись `set_stage_source` · Чтение `get_stage_source` · По умолчанию `""`

Исходный код этапа пересечения шейдеров.

<a id="entry-d34227b208e6dc"></a>

### `source_miss`

Тип `String` · Запись `set_stage_source` · Чтение `get_stage_source` · По умолчанию `""`

Исходный код этапа обработки промаха в шейдере.

<a id="entry-48010ea9822bf3"></a>

### `source_raygen`

Тип `String` · Запись `set_stage_source` · Чтение `get_stage_source` · По умолчанию `""`

Исходный код этапа генерации лучей в шейдере.

<a id="entry-f21f8738384ea8"></a>

### `source_tesselation_control`

Тип `String` · Запись `set_stage_source` · Чтение `get_stage_source` · По умолчанию `""`

Исходный код для этапа управления тесселяцией шейдера.

<a id="entry-7fa64e8ebf3c8f"></a>

### `source_tesselation_evaluation`

Тип `String` · Запись `set_stage_source` · Чтение `get_stage_source` · По умолчанию `""`

Исходный код для этапа оценки тесселяции шейдера.

<a id="entry-1197e55b1a4300"></a>

### `source_vertex`

Тип `String` · Запись `set_stage_source` · Чтение `get_stage_source` · По умолчанию `""`

Исходный код для вершинного этапа шейдера.

## Дополнительные методы в дампе Windows

<a id="entry-5bfeed1b11720e"></a>

### `set_language(language: enum::RenderingDevice.ShaderLanguage) → void`

[rendering_device_binds.h, строка 259](../source/servers/6a6a3208b0af7c.html#f15)

Записывает значение свойства `language`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-044c550ed8b992"></a>

### `get_language() → enum::RenderingDevice.ShaderLanguage`

[rendering_device_binds.h, строка 263](../source/servers/6a6a3208b0af7c.html#f16)

Возвращает значение свойства `language`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [servers/rendering/rendering_device_binds.h](../source/servers/6a6a3208b0af7c.html)
