# VisualShaderNode

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/visual_shader/doc_classes/VisualShaderNode.xml)

Базовый класс для узлов [VisualShader](type-VisualShader.md). Не относится к узлам сцены.

Графы визуальных шейдеров состоят из различных узлов. Каждый узел в графе является отдельным объектом и представлен в виде прямоугольных блоков с заголовком и набором свойств. Каждый узел также имеет порты соединения, которые позволяют подключать его к другим узлам и управлять потоком шейдера.

core · Создание экземпляра через ClassDB отключено · Объект со счётчиком ссылок

## Руководства

- [Using VisualShaders](../manual/tutorials/shaders/visual_shaders.html)

## Методы

<a id="entry-5245a5ff7c5eb1"></a>

### `clear_default_input_values() → void`

[visual_shader.cpp, строка 216](../source/modules/e5cf25a250a153.html#f8)

Очищает значение входных портов по умолчанию.

<a id="entry-ea0a498fb7b885"></a>

### `get_default_input_port(type: int) → int`

[visual_shader.cpp, строка 53](../source/modules/e5cf25a250a153.html#f2)

Модификаторы `const`

Аргумент `type` · Перечисление `VisualShaderNode.PortType`

Возвращает входной порт, который должен быть подключен по умолчанию, когда этот узел создается в результате перетаскивания соединения из существующего узла в пустое место на графике.

<a id="entry-7d5ebe115f987e"></a>

### `get_default_input_values() → Array`

[visual_shader.cpp, строка 395](../source/modules/e5cf25a250a153.html#f38)

Модификаторы `const`

Возвращает [Array](type-Array.md), содержащий значения по умолчанию для всех входных портов узла в форме `[index0, value0, index1, value1, ...]`.

<a id="entry-4bd6130da0a676"></a>

### `get_input_port_default_value(port: int) → Variant`

[visual_shader.cpp, строка 201](../source/modules/e5cf25a250a153.html#f6)

Модификаторы `const`

Возвращает значение по умолчанию для входа `port`.

<a id="entry-6aa0f8b90f9a84"></a>

### `remove_input_port_default_value(port: int) → void`

[visual_shader.cpp, строка 209](../source/modules/e5cf25a250a153.html#f7)

Удаляет значение по умолчанию для входа `port`.

<a id="entry-bc948ed007659f"></a>

### `set_default_input_values(values: Array) → void`

[visual_shader.cpp, строка 404](../source/modules/e5cf25a250a153.html#f39)

Устанавливает значения входных портов по умолчанию с помощью [Array](type-Array.md) в форме `[index0, value0, index1, value1, ...]`. Например: `[0, Vector3(0, 0, 0), 1, Vector3(0, 0, 0)]`.

<a id="entry-a7630ccb6264d3"></a>

### `set_input_port_default_value(port: int, value: Variant, prev_value: Variant = null) → void`

[visual_shader.cpp, строка 65](../source/modules/e5cf25a250a153.html#f5)

Устанавливает значение параметра по умолчанию `value` для выбранного входа `port`.

## Свойства

<a id="entry-df10c1e41e05b4"></a>

### `linked_parent_graph_frame`

Тип `int` · Запись `set_frame` · Чтение `get_frame` · По умолчанию `-1`

Представляет индекс фрейма, с которым связан этот узел. Если установлено значение `-1`, узел не связан ни с одним фреймом.

<a id="entry-278b5e93997392"></a>

### `output_port_for_preview`

Тип `int` · Запись `set_output_port_for_preview` · Чтение `get_output_port_for_preview` · По умолчанию `-1`

Устанавливает индекс выходного порта, который будет показан для предварительного просмотра. Если установлено значение `-1`, ни один порт не будет открыт для предварительного просмотра.

## Константы и перечисления

<a id="entry-9591c0f1219e0b"></a>

### `PORT_TYPE_SCALAR`

Значение `0` · Перечисление `PortType`

Скаляр с плавающей точкой. В коде шейдера преобразуется в тип `float`.

<a id="entry-1fa7ee3b032dec"></a>

### `PORT_TYPE_SCALAR_INT`

Значение `1` · Перечисление `PortType`

Целочисленный скаляр. В коде шейдера переведен в тип `int`.

<a id="entry-9b8d538cbaa221"></a>

### `PORT_TYPE_SCALAR_UINT`

Значение `2` · Перечисление `PortType`

Беззнаковый целочисленный скаляр. Переводится в тип `uint` в коде шейдера.

<a id="entry-9865a5813c4ed5"></a>

### `PORT_TYPE_VECTOR_2D`

Значение `3` · Перечисление `PortType`

2D вектор значений с плавающей точкой. Переведенный в тип `vec2` в коде шейдера.

<a id="entry-2ec85d3ccc0665"></a>

### `PORT_TYPE_VECTOR_3D`

Значение `4` · Перечисление `PortType`

3D вектор значений с плавающей точкой. Переведенный в тип `vec3` в коде шейдера.

<a id="entry-5561c9ebbec9b1"></a>

### `PORT_TYPE_VECTOR_4D`

Значение `5` · Перечисление `PortType`

4D вектор значений с плавающей точкой. Переведено в тип `vec4` в коде шейдера.

<a id="entry-2791a293ad5187"></a>

### `PORT_TYPE_BOOLEAN`

Значение `6` · Перечисление `PortType`

Тип Boolean. В коде шейдера переведен в тип `bool`.

<a id="entry-6db43b16f14e13"></a>

### `PORT_TYPE_TRANSFORM`

Значение `7` · Перечисление `PortType`

Тип преобразования. Переведено в тип `mat4` в коде шейдера.

<a id="entry-418d48ffb1ef72"></a>

### `PORT_TYPE_SAMPLER`

Значение `8` · Перечисление `PortType`

Тип сэмплера. Транслируется в ссылку на униформу сэмплера в коде шейдера. Может использоваться только для входных портов в не-унформных узлах.

<a id="entry-9d58095950abb6"></a>

### `PORT_TYPE_MAX`

Значение `9` · Перечисление `PortType`

Представляет размер перечисления `PortType`.

## Дополнительные методы в дампе Windows

<a id="entry-f1c8a81f7b601f"></a>

### `set_output_port_for_preview(port: int) → void`

[visual_shader.cpp, строка 57](../source/modules/e5cf25a250a153.html#f3)

Записывает значение свойства `output_port_for_preview`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-29168d4434de8b"></a>

### `get_output_port_for_preview() → int`

[visual_shader.cpp, строка 61](../source/modules/e5cf25a250a153.html#f4)

Возвращает значение свойства `output_port_for_preview`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-8c2590f2dae0a7"></a>

### `set_frame(frame: int) → void`

[visual_shader.cpp, строка 363](../source/modules/e5cf25a250a153.html#f30)

Записывает значение свойства `linked_parent_graph_frame`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-26705a94a5140c"></a>

### `get_frame() → int`

[visual_shader.cpp, строка 367](../source/modules/e5cf25a250a153.html#f31)

Возвращает значение свойства `linked_parent_graph_frame`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [modules/visual_shader/visual_shader.cpp](../source/modules/e5cf25a250a153.html)
