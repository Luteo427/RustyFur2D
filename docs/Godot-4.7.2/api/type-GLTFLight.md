# GLTFLight

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/gltf/doc_classes/GLTFLight.xml)

Представляет собой свет glTF.

Представляет собой источник света, определенный расширением `KHR_lights_punctual` glTF.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [Runtime file loading and saving](../manual/tutorials/io/runtime_file_loading_and_saving.html)
- [KHR_lights_punctual glTF extension spec](https://github.com/KhronosGroup/glTF/blob/main/extensions/2.0/Khronos/KHR_lights_punctual)

## Методы

<a id="entry-7960392860a893"></a>

### `from_dictionary(dictionary: Dictionary) → GLTFLight`

[gltf_light.cpp, строка 193](../source/modules/34bcc91d0e3618.html#f16)

Модификаторы `static`

Создает новый экземпляр GLTFLight путем анализа указанного [Dictionary](type-Dictionary.md).

<a id="entry-8c4f3d952235f8"></a>

### `from_node(light_node: Light3D) → GLTFLight`

[gltf_light.cpp, строка 133](../source/modules/34bcc91d0e3618.html#f14)

Модификаторы `static`

Создайте новый экземпляр GLTFLight из заданного узла Godot [Light3D](type-Light3D.md).

<a id="entry-42a7e1515caa1e"></a>

### `get_additional_data(extension_name: StringName) → Variant`

[gltf_light.cpp, строка 253](../source/modules/34bcc91d0e3618.html#f18)

Читает дополнительное значение по имени расширения или ключу в данных glTF-объекта.

<a id="entry-200d0d9f98acfa"></a>

### `set_additional_data(extension_name: StringName, additional_data: Variant) → void`

[gltf_light.cpp, строка 257](../source/modules/34bcc91d0e3618.html#f19)

Сохраняет дополнительное значение под указанным именем для последующей обработки расширением glTF.

<a id="entry-30c1e57bae9857"></a>

### `to_dictionary() → Dictionary`

[gltf_light.cpp, строка 227](../source/modules/34bcc91d0e3618.html#f17)

Модификаторы `const`

Сериализует этот экземпляр GLTFLight в [Dictionary](type-Dictionary.md).

<a id="entry-7b454b08268ffd"></a>

### `to_node() → Light3D`

[gltf_light.cpp, строка 162](../source/modules/34bcc91d0e3618.html#f15)

Модификаторы `const`

Преобразует этот экземпляр GLTFLight в узел Godot [Light3D](type-Light3D.md).

## Свойства

<a id="entry-da950eb218d3eb"></a>

### `color`

Тип `Color` · Запись `set_color` · Чтение `get_color` · По умолчанию `Color(1, 1, 1, 1)` · keywords `colour`

[Color](type-Color.md) света в линейном пространстве. По умолчанию белый. Черный цвет приводит к тому, что свет не оказывает никакого эффекта.
Это значение линейно для соответствия glTF, но будет преобразовано в нелинейное sRGB при создании узла Godot [Light3D](type-Light3D.md) при импорте или преобразовано в линейное при экспорте Godot [Light3D](type-Light3D.md) в glTF.

<a id="entry-13efb85d999e41"></a>

### `inner_cone_angle`

Тип `float` · Запись `set_inner_cone_angle` · Чтение `get_inner_cone_angle` · По умолчанию `0.0`

Внутренний угол конуса в прожекторе. Должен быть меньше или равен внешнему углу конуса.
В пределах этого угла свет имеет полную яркость. Между внутренним и внешним углами конуса происходит переход от полной яркости к нулевой яркости. При создании Godot [SpotLight3D](type-SpotLight3D.md) соотношение между внутренним и внешним углами конуса используется для расчета затухания света.

<a id="entry-c37e4db888f30c"></a>

### `intensity`

Тип `float` · Запись `set_intensity` · Чтение `get_intensity` · По умолчанию `1.0`

Интенсивность света. Выражается в канделах (люменах на стерадиан) для точечных и прожекторных источников света и в люксах (люменах на м²) для направленных источников света. При создании света Godot это значение преобразуется в безразмерный множитель.

<a id="entry-e40d9fbee91c5d"></a>

### `light_type`

Тип `String` · Запись `set_light_type` · Чтение `get_light_type` · По умолчанию `""`

Тип света. Значения, принимаемые Godot, — «point», «spot» и «directional», что соответствует [OmniLight3D](type-OmniLight3D.md), [SpotLight3D](type-SpotLight3D.md) и [DirectionalLight3D](type-DirectionalLight3D.md) Godot соответственно.

<a id="entry-fcb6737245a9e8"></a>

### `outer_cone_angle`

Тип `float` · Запись `set_outer_cone_angle` · Чтение `get_outer_cone_angle` · По умолчанию `0.7853982`

Внешний угол конуса в прожекторе. Должен быть больше или равен внутреннему углу.
Под этим углом свет падает до нулевой яркости. Между внутренним и внешним углами конуса происходит переход от полной яркости к нулевой яркости. Если этот угол равен половине оборота, то прожектор излучает во всех направлениях. При создании Godot [SpotLight3D](type-SpotLight3D.md) внешний угол конуса используется как угол прожектора.

<a id="entry-a0f1fc78365224"></a>

### `range`

Тип `float` · Запись `set_range` · Чтение `get_range` · По умолчанию `inf`

Диапазон света, за пределами которого свет не оказывает никакого эффекта. Светильники glTF без определенного диапазона ведут себя как физические светильники (имеющие бесконечный диапазон). При создании света Godot диапазон ограничивается до `4096.0`.

## Дополнительные методы в дампе Windows

<a id="entry-465d04b33bcdb0"></a>

### `get_color() → Color`

[gltf_light.cpp, строка 85](../source/modules/34bcc91d0e3618.html#f2)

Возвращает значение свойства `color`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-5852d14330e554"></a>

### `set_color(color: Color) → void`

[gltf_light.cpp, строка 89](../source/modules/34bcc91d0e3618.html#f3)

Записывает значение свойства `color`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a1bf30c505b65f"></a>

### `get_intensity() → float`

[gltf_light.cpp, строка 93](../source/modules/34bcc91d0e3618.html#f4)

Возвращает значение свойства `intensity`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-3542d8356d31d3"></a>

### `set_intensity(intensity: float) → void`

[gltf_light.cpp, строка 97](../source/modules/34bcc91d0e3618.html#f5)

Записывает значение свойства `intensity`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a1b70bfbdcd027"></a>

### `get_light_type() → String`

[gltf_light.cpp, строка 101](../source/modules/34bcc91d0e3618.html#f6)

Возвращает значение свойства `light_type`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-54f486405241cd"></a>

### `set_light_type(light_type: String) → void`

[gltf_light.cpp, строка 105](../source/modules/34bcc91d0e3618.html#f7)

Записывает значение свойства `light_type`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-218b35e9fd98fe"></a>

### `get_range() → float`

[gltf_light.cpp, строка 109](../source/modules/34bcc91d0e3618.html#f8)

Возвращает значение свойства `range`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-ec606dcd737818"></a>

### `set_range(range: float) → void`

[gltf_light.cpp, строка 113](../source/modules/34bcc91d0e3618.html#f9)

Записывает значение свойства `range`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-2f93976f9ec7e7"></a>

### `get_inner_cone_angle() → float`

[gltf_light.cpp, строка 117](../source/modules/34bcc91d0e3618.html#f10)

Возвращает значение свойства `inner_cone_angle`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-c927215af7f1a6"></a>

### `set_inner_cone_angle(inner_cone_angle: float) → void`

[gltf_light.cpp, строка 121](../source/modules/34bcc91d0e3618.html#f11)

Записывает значение свойства `inner_cone_angle`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-68344ea76fe5b3"></a>

### `get_outer_cone_angle() → float`

[gltf_light.cpp, строка 125](../source/modules/34bcc91d0e3618.html#f12)

Возвращает значение свойства `outer_cone_angle`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-ca414482d67200"></a>

### `set_outer_cone_angle(outer_cone_angle: float) → void`

[gltf_light.cpp, строка 129](../source/modules/34bcc91d0e3618.html#f13)

Записывает значение свойства `outer_cone_angle`. Ограничения и смысл значения приведены в описании свойства выше.

## Реализация в исходниках

- [modules/gltf/extensions/gltf_light.cpp](../source/modules/34bcc91d0e3618.html)
