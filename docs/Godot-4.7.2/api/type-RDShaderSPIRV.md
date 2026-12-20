# RDShaderSPIRV

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/RDShaderSPIRV.xml)

Промежуточное представление SPIR-V как часть [RDShaderFile](type-RDShaderFile.md) (используется в [RenderingDevice](type-RenderingDevice.md)).

[RDShaderSPIRV](type-RDShaderSPIRV.md) представляет код [SPIR-V](https://www.khronos.org/spir/) файла [RDShaderFile](type-RDShaderFile.md) для различных этапов шейдера, а также возможные сообщения об ошибках компиляции. SPIR-V — это низкоуровневое промежуточное представление шейдера. Это промежуточное представление не используется напрямую графическими процессорами для рендеринга, но может быть скомпилировано в двоичные шейдеры, понятные графическим процессорам. В отличие от скомпилированных шейдеров, SPIR-V переносим между моделями графических процессоров и версиями драйверов.
Этот объект используется в [RenderingDevice](type-RenderingDevice.md).

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-ee147f5e04337e"></a>

### `get_stage_bytecode(stage: int) → PackedByteArray`

[rendering_device_binds.h, строка 303](../source/servers/6a6a3208b0af7c.html#f19)

Модификаторы `const`

Аргумент `stage` · Перечисление `RenderingDevice.ShaderStage`

Эквивалентно получению одного из `bytecode_compute`, `bytecode_fragment`, `bytecode_tesselation_control`, `bytecode_tesselation_evaluation`, `bytecode_vertex`.

<a id="entry-ec16e0688a7abc"></a>

### `get_stage_compile_error(stage: int) → String`

[rendering_device_binds.h, строка 326](../source/servers/6a6a3208b0af7c.html#f22)

Модификаторы `const`

Аргумент `stage` · Перечисление `RenderingDevice.ShaderStage`

Возвращает сообщение об ошибке компиляции для указанного шейдера `stage`. Эквивалентно получению одного из `compile_error_compute`, `compile_error_fragment`, `compile_error_tesselation_control`, `compile_error_tesselation_evaluation`, `compile_error_vertex`.

<a id="entry-4173a8a6dedddb"></a>

### `set_stage_bytecode(stage: int, bytecode: PackedByteArray) → void`

[rendering_device_binds.h, строка 298](../source/servers/6a6a3208b0af7c.html#f18)

Аргумент `stage` · Перечисление `RenderingDevice.ShaderStage`

Устанавливает SPIR-V `bytecode` для заданного шейдера `stage`. Эквивалентно установке одного из `bytecode_compute`, `bytecode_fragment`, `bytecode_tesselation_control`, `bytecode_tesselation_evaluation`, `bytecode_vertex`.

<a id="entry-6cc27fde25ed50"></a>

### `set_stage_compile_error(stage: int, compile_error: String) → void`

[rendering_device_binds.h, строка 321](../source/servers/6a6a3208b0af7c.html#f21)

Аргумент `stage` · Перечисление `RenderingDevice.ShaderStage`

Устанавливает сообщение об ошибке компиляции для заданного шейдера `stage` на `compile_error`. Эквивалентно установке одного из `compile_error_compute`, `compile_error_fragment`, `compile_error_tesselation_control`, `compile_error_tesselation_evaluation`, `compile_error_vertex`.

## Свойства

<a id="entry-f322d503d4818c"></a>

### `bytecode_any_hit`

Тип `PackedByteArray` · Запись `set_stage_bytecode` · Чтение `get_stage_bytecode` · По умолчанию `PackedByteArray()`

Байт-код SPIR-V для этапа обработки любого попадания.

<a id="entry-d28e35d69ca7d6"></a>

### `bytecode_closest_hit`

Тип `PackedByteArray` · Запись `set_stage_bytecode` · Чтение `get_stage_bytecode` · По умолчанию `PackedByteArray()`

Байт-код SPIR-V для этапа шейдера ближайшего попадания.

<a id="entry-f56c8af41cfae5"></a>

### `bytecode_compute`

Тип `PackedByteArray` · Запись `set_stage_bytecode` · Чтение `get_stage_bytecode` · По умолчанию `PackedByteArray()`

Байт-код SPIR-V для этапа вычислительного шейдера.

<a id="entry-e175bd9fc16505"></a>

### `bytecode_fragment`

Тип `PackedByteArray` · Запись `set_stage_bytecode` · Чтение `get_stage_bytecode` · По умолчанию `PackedByteArray()`

Байт-код SPIR-V для этапа фрагментного шейдера.

<a id="entry-0f322863ab2605"></a>

### `bytecode_intersection`

Тип `PackedByteArray` · Запись `set_stage_bytecode` · Чтение `get_stage_bytecode` · По умолчанию `PackedByteArray()`

Байт-код SPIR-V для этапа шейдера пересечения.

<a id="entry-f1dc85f76b7a29"></a>

### `bytecode_miss`

Тип `PackedByteArray` · Запись `set_stage_bytecode` · Чтение `get_stage_bytecode` · По умолчанию `PackedByteArray()`

Байт-код SPIR-V для этапа шейдера промаха.

<a id="entry-8d6fe008900dee"></a>

### `bytecode_raygen`

Тип `PackedByteArray` · Запись `set_stage_bytecode` · Чтение `get_stage_bytecode` · По умолчанию `PackedByteArray()`

Байт-код SPIR-V для этапа генерации лучей в шейдере.

<a id="entry-517745df394bd5"></a>

### `bytecode_tesselation_control`

Тип `PackedByteArray` · Запись `set_stage_bytecode` · Чтение `get_stage_bytecode` · По умолчанию `PackedByteArray()`

Байт-код SPIR-V для этапа шейдера управления тесселяцией.

<a id="entry-52cf55abd819a6"></a>

### `bytecode_tesselation_evaluation`

Тип `PackedByteArray` · Запись `set_stage_bytecode` · Чтение `get_stage_bytecode` · По умолчанию `PackedByteArray()`

Байт-код SPIR-V для этапа шейдера оценки тесселяции.

<a id="entry-c718ca74c8dfe8"></a>

### `bytecode_vertex`

Тип `PackedByteArray` · Запись `set_stage_bytecode` · Чтение `get_stage_bytecode` · По умолчанию `PackedByteArray()`

Байт-код SPIR-V для этапа вершинного шейдера.

<a id="entry-957726827b9fa9"></a>

### `compile_error_any_hit`

Тип `String` · Запись `set_stage_compile_error` · Чтение `get_stage_compile_error` · По умолчанию `""`

Сообщение об ошибке компиляции для этапа шейдера "любое попадание" (устанавливается компилятором SPIR-V и Godot). Если сообщение пустое, компиляция шейдера прошла успешно.

<a id="entry-6d856251bb7c26"></a>

### `compile_error_closest_hit`

Тип `String` · Запись `set_stage_compile_error` · Чтение `get_stage_compile_error` · По умолчанию `""`

Сообщение об ошибке компиляции для этапа шейдера ближайшего попадания (задается компилятором SPIR-V и Godot). Если поле пустое, компиляция шейдера прошла успешно.

<a id="entry-529ce743e7e0d9"></a>

### `compile_error_compute`

Тип `String` · Запись `set_stage_compile_error` · Чтение `get_stage_compile_error` · По умолчанию `""`

Сообщение об ошибке компиляции для этапа вычислительного шейдера (устанавливается компилятором SPIR-V и Godot). Если пусто, компиляция шейдера прошла успешно.

<a id="entry-0c6750df9f5f3c"></a>

### `compile_error_fragment`

Тип `String` · Запись `set_stage_compile_error` · Чтение `get_stage_compile_error` · По умолчанию `""`

Сообщение об ошибке компиляции для этапа фрагментного шейдера (устанавливается компилятором SPIR-V и Godot). Если пусто, компиляция шейдера прошла успешно.

<a id="entry-cbd2daaf7b10fa"></a>

### `compile_error_intersection`

Тип `String` · Запись `set_stage_compile_error` · Чтение `get_stage_compile_error` · По умолчанию `""`

Сообщение об ошибке компиляции для этапа шейдера пересечения (устанавливается компилятором SPIR-V и Godot). Если сообщение пустое, компиляция шейдера прошла успешно.

<a id="entry-2616e95d9f807a"></a>

### `compile_error_miss`

Тип `String` · Запись `set_stage_compile_error` · Чтение `get_stage_compile_error` · По умолчанию `""`

Сообщение об ошибке компиляции для этапа промаха шейдера (устанавливается компилятором SPIR-V и Godot). Если сообщение пустое, компиляция шейдера прошла успешно.

<a id="entry-0cb6f858a53ee2"></a>

### `compile_error_raygen`

Тип `String` · Запись `set_stage_compile_error` · Чтение `get_stage_compile_error` · По умолчанию `""`

Сообщение об ошибке компиляции на этапе генерации шейдера лучей (устанавливается компилятором SPIR-V и Godot). Если сообщение пустое, компиляция шейдера прошла успешно.

<a id="entry-b152c551c30541"></a>

### `compile_error_tesselation_control`

Тип `String` · Запись `set_stage_compile_error` · Чтение `get_stage_compile_error` · По умолчанию `""`

Сообщение об ошибке компиляции для этапа шейдера управления тесселяцией (устанавливается компилятором SPIR-V и Godot). Если пусто, компиляция шейдера прошла успешно.

<a id="entry-86d442068024bf"></a>

### `compile_error_tesselation_evaluation`

Тип `String` · Запись `set_stage_compile_error` · Чтение `get_stage_compile_error` · По умолчанию `""`

Сообщение об ошибке компиляции для этапа шейдера оценки тесселяции (устанавливается компилятором SPIR-V и Godot). Если пусто, компиляция шейдера прошла успешно.

<a id="entry-bc008d3af9d8dd"></a>

### `compile_error_vertex`

Тип `String` · Запись `set_stage_compile_error` · Чтение `get_stage_compile_error` · По умолчанию `""`

Сообщение об ошибке компиляции для этапа вершинного шейдера (устанавливается компилятором SPIR-V и Godot). Если пусто, компиляция шейдера прошла успешно.

## Реализация в исходниках

- [servers/rendering/rendering_device_binds.h](../source/servers/6a6a3208b0af7c.html)
