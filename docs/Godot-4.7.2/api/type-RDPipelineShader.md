# RDPipelineShader

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/RDPipelineShader.xml)

Конвейерный шейдер (используется [RenderingDevice](type-RenderingDevice.md)).

Оборачивает ресурс шейдера и позволяет применять константы специализации во время создания конвейера.
Используется методом `RenderingDevice.raytracing_pipeline_create` для генерации лучей, шейдеров промахов и попаданий. Конвейер автоматически выбирает необходимый этап шейдера.

**experimental** 

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Свойства

<a id="entry-d914d76a2dd60a"></a>

### `shader`

Тип `RID` · Запись `set_shader` · Чтение `get_shader` · По умолчанию `RID()`

Ресурс шейдера. Необходимый этап выбирается конвейером.

<a id="entry-b959c00a6fe066"></a>

### `specialization_constants`

Тип `RDPipelineSpecializationConstant[]` · Запись `set_specialization_constants` · Чтение `get_specialization_constants` · По умолчанию `[]`

Константы специализации, применяемые к выбранному этапу шейдера во время создания конвейера.

## Дополнительные методы в дампе Windows

<a id="entry-b4d87a3e2d5daa"></a>

### `set_shader(p_member: RID) → void`

Записывает значение свойства `shader`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-7c9fdff7e5e3fe"></a>

### `get_shader() → RID`

Возвращает значение свойства `shader`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-13fa0635a3998f"></a>

### `set_specialization_constants(specialization_constants: typedarray::RDPipelineSpecializationConstant) → void`

Записывает значение свойства `specialization_constants`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-9d0645fd5c2e7b"></a>

### `get_specialization_constants() → typedarray::RDPipelineSpecializationConstant`

[rendering_device_binds.h, строка 817](../source/servers/6a6a3208b0af7c.html#f62)

Возвращает значение свойства `specialization_constants`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [servers/rendering/rendering_device_binds.h](../source/servers/6a6a3208b0af7c.html)
