# RDShaderFile

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/RDShaderFile.xml)

Скомпилированный файл шейдера в формате SPIR-V (используется [RenderingDevice](type-RenderingDevice.md)). Не путать с собственным [Shader](type-Shader.md) Годо.

Скомпилированный файл шейдера в форме SPIR-V.
См. также [RDShaderSource](type-RDShaderSource.md). [RDShaderFile](type-RDShaderFile.md) предназначен только для использования с API [RenderingDevice](type-RenderingDevice.md). Его не следует путать с собственным ресурсом Godot [Shader](type-Shader.md), который различные узлы Godot используют для высокоуровневого программирования шейдеров.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-c25f60342fcbf5"></a>

### `get_spirv(version: StringName = &"") → RDShaderSPIRV`

[rendering_device_binds.h, строка 377](../source/servers/6a6a3208b0af7c.html#f25)

Модификаторы `const`

Возвращает промежуточное представление SPIR-V для указанного шейдера `version`.

<a id="entry-d36a66fd44c250"></a>

### `get_version_list() → StringName[]`

[rendering_device_binds.h, строка 387](../source/servers/6a6a3208b0af7c.html#f27)

Модификаторы `const`

Возвращает список скомпилированных версий для этого шейдера.

<a id="entry-2158c33dff37d0"></a>

### `set_bytecode(bytecode: RDShaderSPIRV, version: StringName = &"") → void`

[rendering_device_binds.h, строка 371](../source/servers/6a6a3208b0af7c.html#f24)

Устанавливает SPIR-V `bytecode`, который будет скомпилирован для указанной `version`.

## Свойства

<a id="entry-66f421426bd013"></a>

### `base_error`

Тип `String` · Запись `set_base_error` · Чтение `get_base_error` · По умолчанию `""`

Базовое сообщение об ошибке компиляции, которое указывает на ошибки, не связанные с определенным этапом шейдера, если не пусто. Если пусто, компиляция шейдера не обязательно успешна (проверьте члены сообщения об ошибке [RDShaderSPIRV](type-RDShaderSPIRV.md)).

## Дополнительные методы в дампе Windows

<a id="entry-0f83cb7444d65e"></a>

### `set_base_error(error: String) → void`

[rendering_device_binds.h, строка 401](../source/servers/6a6a3208b0af7c.html#f28)

Записывает значение свойства `base_error`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b98657fbf97a44"></a>

### `get_base_error() → String`

[rendering_device_binds.h, строка 406](../source/servers/6a6a3208b0af7c.html#f29)

Возвращает значение свойства `base_error`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [servers/rendering/rendering_device_binds.cpp](../source/servers/61a7ff21eb3ffa.html)
- [servers/rendering/rendering_device_binds.h](../source/servers/6a6a3208b0af7c.html)
