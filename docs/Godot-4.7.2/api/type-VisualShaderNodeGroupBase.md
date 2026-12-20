# VisualShaderNodeGroupBase

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [VisualShaderNodeResizableBase](type-VisualShaderNodeResizableBase.md) → [VisualShaderNode](type-VisualShaderNode.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/visual_shader/doc_classes/VisualShaderNodeGroupBase.xml)

Базовый класс для семейства узлов с переменным числом входных и выходных портов в графе визуального шейдера.

В настоящее время не имеет прямого применения, вместо этого используйте производные классы.

core · Создание экземпляра через ClassDB отключено · Объект со счётчиком ссылок

## Методы

<a id="entry-cb8b599206bc33"></a>

### `add_input_port(id: int, type: int, name: String) → void`

[visual_shader.cpp, строка 4857](../source/modules/e5cf25a250a153.html#f244)

Добавляет входной порт с указанным `type` (см. `VisualShaderNode.PortType`) и `name`.

<a id="entry-95674bd460f8d6"></a>

### `add_output_port(id: int, type: int, name: String) → void`

[visual_shader.cpp, строка 4931](../source/modules/e5cf25a250a153.html#f248)

Добавляет выходной порт с указанным `type` (см. `VisualShaderNode.PortType`) и `name`.

<a id="entry-5b960d59f8c921"></a>

### `clear_input_ports() → void`

[visual_shader.cpp, строка 5005](../source/modules/e5cf25a250a153.html#f252)

Удаляет все ранее указанные входные порты.

<a id="entry-5e92498a3027e9"></a>

### `clear_output_ports() → void`

[visual_shader.cpp, строка 5009](../source/modules/e5cf25a250a153.html#f253)

Удаляет все ранее указанные выходные порты.

<a id="entry-5563d62e82b9e5"></a>

### `get_free_input_port_id() → int`

[visual_shader.cpp, строка 5155](../source/modules/e5cf25a250a153.html#f262)

Модификаторы `const`

Возвращает свободный идентификатор входного порта, который можно использовать в `add_input_port`.

<a id="entry-d6824bfb5000ba"></a>

### `get_free_output_port_id() → int`

[visual_shader.cpp, строка 5159](../source/modules/e5cf25a250a153.html#f263)

Модификаторы `const`

Возвращает идентификатор свободного выходного порта, который можно использовать в `add_output_port`.

<a id="entry-e025e92d660987"></a>

### `get_input_port_count() → int`

[visual_shader.cpp, строка 4923](../source/modules/e5cf25a250a153.html#f246)

Модификаторы `const`

Возвращает количество используемых входных портов. Альтернатива для `get_free_input_port_id`.

<a id="entry-b33304431e8861"></a>

### `get_inputs() → String`

[visual_shader.cpp, строка 4804](../source/modules/e5cf25a250a153.html#f240)

Модификаторы `const`

Возвращает [String](type-String.md) описание входных портов в виде списка, разделенного двоеточиями, в формате `id,type,name;` (см. `add_input_port`).

<a id="entry-2b8d952b234334"></a>

### `get_output_port_count() → int`

[visual_shader.cpp, строка 4997](../source/modules/e5cf25a250a153.html#f250)

Модификаторы `const`

Возвращает количество используемых выходных портов. Альтернатива для `get_free_output_port_id`.

<a id="entry-afe7ae41055d28"></a>

### `get_outputs() → String`

[visual_shader.cpp, строка 4836](../source/modules/e5cf25a250a153.html#f242)

Модификаторы `const`

Возвращает [String](type-String.md) описание выходных портов в виде списка, разделенного двоеточиями, в формате `id,type,name;` (см. `add_output_port`).

<a id="entry-dc98fdec1b91d2"></a>

### `has_input_port(id: int) → bool`

[visual_shader.cpp, строка 4927](../source/modules/e5cf25a250a153.html#f247)

Модификаторы `const`

Возвращает `true`, если указанный входной порт существует.

<a id="entry-39cedc266e4ac2"></a>

### `has_output_port(id: int) → bool`

[visual_shader.cpp, строка 5001](../source/modules/e5cf25a250a153.html#f251)

Модификаторы `const`

Возвращает `true`, если указанный входной порт существует.

<a id="entry-a97d20073cdb51"></a>

### `is_valid_port_name(name: String) → bool`

[visual_shader.cpp, строка 4840](../source/modules/e5cf25a250a153.html#f243)

Модификаторы `const`

Возвращает `true`, если указанное имя порта не переопределяет существующее имя порта и является допустимым в шейдере.

<a id="entry-f05e5a15dabf72"></a>

### `remove_input_port(id: int) → void`

[visual_shader.cpp, строка 4897](../source/modules/e5cf25a250a153.html#f245)

Удаляет указанный входной порт.

<a id="entry-ad18d9a7810b15"></a>

### `remove_output_port(id: int) → void`

[visual_shader.cpp, строка 4971](../source/modules/e5cf25a250a153.html#f249)

Удаляет указанный выходной порт.

<a id="entry-71f4962e0f1507"></a>

### `set_input_port_name(id: int, name: String) → void`

[visual_shader.cpp, строка 5048](../source/modules/e5cf25a250a153.html#f256)

Переименовывает указанный входной порт.

<a id="entry-3c35c37539d0f0"></a>

### `set_input_port_type(id: int, type: int) → void`

[visual_shader.cpp, строка 5013](../source/modules/e5cf25a250a153.html#f254)

Устанавливает тип указанного входного порта (см. `VisualShaderNode.PortType`).

<a id="entry-c01ac934f51460"></a>

### `set_inputs(inputs: String) → void`

[visual_shader.cpp, строка 4776](../source/modules/e5cf25a250a153.html#f239)

Определяет все входные порты с помощью [String](type-String.md), отформатированного как список, разделенный двоеточиями: `id,type,name;` (см. `add_input_port`).

<a id="entry-bd78c35a633ed8"></a>

### `set_output_port_name(id: int, name: String) → void`

[visual_shader.cpp, строка 5119](../source/modules/e5cf25a250a153.html#f260)

Переименовывает указанный выходной порт.

<a id="entry-c9dce630368e49"></a>

### `set_output_port_type(id: int, type: int) → void`

[visual_shader.cpp, строка 5083](../source/modules/e5cf25a250a153.html#f258)

Устанавливает тип указанного выходного порта (см. `VisualShaderNode.PortType`).

<a id="entry-275ea5cb75b485"></a>

### `set_outputs(outputs: String) → void`

[visual_shader.cpp, строка 4808](../source/modules/e5cf25a250a153.html#f241)

Определяет все выходные порты с помощью [String](type-String.md), отформатированной как список, разделенный двоеточиями: `id,type,name;` (см. `add_output_port`).

## Реализация в исходниках

- [modules/visual_shader/visual_shader.cpp](../source/modules/e5cf25a250a153.html)
- [modules/visual_shader/visual_shader.h](../source/modules/d97ec04b4ad085.html)
