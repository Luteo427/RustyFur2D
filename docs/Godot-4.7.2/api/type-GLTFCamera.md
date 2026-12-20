# GLTFCamera

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/gltf/doc_classes/GLTFCamera.xml)

Представляет собой камеру glTF.

Представляет камеру, определенную базовой спецификацией glTF.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [Runtime file loading and saving](../manual/tutorials/io/runtime_file_loading_and_saving.html)
- [glTF camera detailed specification](https://registry.khronos.org/glTF/specs/2.0/glTF-2.0.html#reference-camera)
- [glTF camera spec and example file](https://github.com/KhronosGroup/glTF-Tutorials/blob/master/gltfTutorial/gltfTutorial_015_SimpleCameras.md)

## Методы

<a id="entry-00899c664fe361"></a>

### `from_dictionary(dictionary: Dictionary) → GLTFCamera`

[gltf_camera.cpp, строка 104](../source/modules/5742afd6d61fcf.html#f4)

Модификаторы `static`

Создает новый экземпляр GLTFCamera путем анализа указанного [Dictionary](type-Dictionary.md).

<a id="entry-567d233e192773"></a>

### `from_node(camera_node: Camera3D) → GLTFCamera`

[gltf_camera.cpp, строка 78](../source/modules/5742afd6d61fcf.html#f2)

Модификаторы `static`

Создайте новый экземпляр GLTFCamera из заданного узла Godot [Camera3D](type-Camera3D.md).

<a id="entry-30c1e57bae9857"></a>

### `to_dictionary() → Dictionary`

[gltf_camera.cpp, строка 133](../source/modules/5742afd6d61fcf.html#f5)

Модификаторы `const`

Сериализует этот экземпляр GLTFCamera в [Dictionary](type-Dictionary.md).

<a id="entry-146b0d310a9910"></a>

### `to_node() → Camera3D`

[gltf_camera.cpp, строка 92](../source/modules/5742afd6d61fcf.html#f3)

Модификаторы `const`

Преобразует этот экземпляр GLTFCamera в узел Godot [Camera3D](type-Camera3D.md).

## Свойства

<a id="entry-535fda7ade4066"></a>

### `depth_far`

Тип `float` · Запись `set_depth_far` · Чтение `get_depth_far` · По умолчанию `4000.0`

Расстояние до дальней границы отбраковки для этой камеры относительно ее локальной оси Z, в метрах. Это соответствует свойству `zfar` glTF.

<a id="entry-f2becb841a6f31"></a>

### `depth_near`

Тип `float` · Запись `set_depth_near` · Чтение `get_depth_near` · По умолчанию `0.05`

Расстояние до ближней границы отбраковки для этой камеры относительно ее локальной оси Z, в метрах. Это соответствует свойству `znear` glTF.

<a id="entry-03923c09ee8231"></a>

### `fov`

Тип `float` · Запись `set_fov` · Чтение `get_fov` · По умолчанию `1.3089969`

FOV камеры. Этот класс и glTF определяют FOV камеры в радианах, тогда как Godot использует градусы. Это соответствует свойству `yfov` glTF. Это значение используется только для перспективных камер, когда `perspective` равно `true`.

<a id="entry-85ac01bf1d6d86"></a>

### `perspective`

Тип `bool` · Запись `set_perspective` · Чтение `get_perspective` · По умолчанию `true`

Если `true`, камера находится в перспективном режиме. В противном случае камера находится в ортографическом/ортогональном режиме. Это соответствует свойству `type` камеры glTF. Для получения дополнительной информации см. `Camera3D.projection` и спецификацию glTF.

<a id="entry-272740b85ad1b9"></a>

### `size_mag`

Тип `float` · Запись `set_size_mag` · Чтение `get_size_mag` · По умолчанию `0.5`

Размер камеры. Этот класс и glTF определяют величину размера камеры как радиус в метрах, в то время как Godot определяет его как диаметр в метрах. Это соответствует свойству glTF `ymag`. Это значение используется только для орфографических/ортогональных камер, когда `perspective` равно `false`.

## Дополнительные методы в дампе Windows

<a id="entry-2fb41f0730471d"></a>

### `get_perspective() → bool`

[gltf_camera.h, строка 59](../source/modules/8e0fc1950aa470.html#f0)

Возвращает значение свойства `perspective`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-9538b2ded4fffe"></a>

### `set_perspective(perspective: bool) → void`

[gltf_camera.h, строка 60](../source/modules/8e0fc1950aa470.html#f1)

Записывает значение свойства `perspective`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b04108ef7bf40e"></a>

### `get_fov() → float`

[gltf_camera.h, строка 61](../source/modules/8e0fc1950aa470.html#f2)

Возвращает значение свойства `fov`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-539930a201e814"></a>

### `set_fov(fov: float) → void`

[gltf_camera.h, строка 62](../source/modules/8e0fc1950aa470.html#f3)

Записывает значение свойства `fov`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-de9c8028eebd4a"></a>

### `get_size_mag() → float`

[gltf_camera.h, строка 63](../source/modules/8e0fc1950aa470.html#f4)

Возвращает значение свойства `size_mag`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-d5313a7c1eaf90"></a>

### `set_size_mag(size_mag: float) → void`

[gltf_camera.h, строка 64](../source/modules/8e0fc1950aa470.html#f5)

Записывает значение свойства `size_mag`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-de36a86f010bb7"></a>

### `get_depth_far() → float`

[gltf_camera.h, строка 65](../source/modules/8e0fc1950aa470.html#f6)

Возвращает значение свойства `depth_far`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-68abe833a7e191"></a>

### `set_depth_far(zdepth_far: float) → void`

[gltf_camera.h, строка 66](../source/modules/8e0fc1950aa470.html#f7)

Записывает значение свойства `depth_far`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b11f8a05b06107"></a>

### `get_depth_near() → float`

[gltf_camera.h, строка 67](../source/modules/8e0fc1950aa470.html#f8)

Возвращает значение свойства `depth_near`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-e650be2f62d175"></a>

### `set_depth_near(zdepth_near: float) → void`

[gltf_camera.h, строка 68](../source/modules/8e0fc1950aa470.html#f9)

Записывает значение свойства `depth_near`. Ограничения и смысл значения приведены в описании свойства выше.

## Реализация в исходниках

- [modules/gltf/structures/gltf_camera.cpp](../source/modules/5742afd6d61fcf.html)
- [modules/gltf/structures/gltf_camera.h](../source/modules/8e0fc1950aa470.html)
