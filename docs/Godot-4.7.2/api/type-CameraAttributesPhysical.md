# CameraAttributesPhysical

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [CameraAttributes](type-CameraAttributes.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/CameraAttributesPhysical.xml)

Настройки камеры на основе физики.

[CameraAttributesPhysical](type-CameraAttributesPhysical.md) используется для установки параметров рендеринга на основе настроек физически корректной камеры. Он отвечает за экспозицию, автоматическую экспозицию и глубину резкости.
При использовании в [WorldEnvironment](type-WorldEnvironment.md) он предоставляет настройки по умолчанию для экспозиции, автоматической экспозиции и глубины резкости, которые будут использоваться всеми камерами без собственных [CameraAttributes](type-CameraAttributes.md), включая камеру редактора. При использовании в [Camera3D](type-Camera3D.md) он переопределит любые [CameraAttributes](type-CameraAttributes.md), установленные в [WorldEnvironment](type-WorldEnvironment.md), и переопределит свойства `Camera3D.far`, `Camera3D.near`, `Camera3D.fov` и `Camera3D.keep_aspect` [Camera3D](type-Camera3D.md). При использовании в [VoxelGI](type-VoxelGI.md) или [LightmapGI](type-LightmapGI.md) будут использоваться только настройки экспозиции.
Настройки по умолчанию предназначены для использования на открытом воздухе; советы по настройкам для использования в помещении можно найти в документации к каждой настройке.
**Примечание:** Размытие глубины резкости поддерживается только в методах рендеринга Forward+ и Mobile, но не в режиме совместимости.
**Примечание:** Автоматическая экспозиция поддерживается только в методе рендеринга Forward+, но не в режимах Mobile или Compatibility.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [Physical light and camera units](../manual/tutorials/3d/physical_light_and_camera_units.html)

## Методы

<a id="entry-197dcc57c4c67e"></a>

### `get_fov() → float`

[camera_attributes.cpp, строка 381](../source/scene/d8ac147417d7e3.html#f53)

Модификаторы `const`

Возвращает вертикальное поле зрения, которое соответствует `frustum_focal_length`. Это значение вычисляется внутренне всякий раз, когда изменяется `frustum_focal_length`.

## Свойства

<a id="entry-f6bbdd71732d1a"></a>

### `auto_exposure_max_exposure_value`

Тип `float` · Запись `set_auto_exposure_max_exposure_value` · Чтение `get_auto_exposure_max_exposure_value` · По умолчанию `10.0`

Максимальная яркость (в EV100), используемая при расчете автоэкспозиции. При расчете средней яркости сцены цветовые значения будут ограничены по крайней мере этим значением. Это ограничивает автоэкспозицию от экспонирования ниже определенной яркости, что приводит к точке отсечения, в которой сцена останется яркой.

<a id="entry-a81ecc2391ef09"></a>

### `auto_exposure_min_exposure_value`

Тип `float` · Запись `set_auto_exposure_min_exposure_value` · Чтение `get_auto_exposure_min_exposure_value` · По умолчанию `-8.0`

Минимальная яркость (в EV100), используемая при расчете автоэкспозиции. При расчете средней яркости сцены цветовые значения будут ограничены по крайней мере этим значением. Это ограничивает автоэкспозицию от экспонирования выше определенной яркости, что приводит к точке отсечения, в которой сцена останется темной.

<a id="entry-08eff8a2fcc545"></a>

### `exposure_aperture`

Тип `float` · Запись `set_aperture` · Чтение `get_aperture` · По умолчанию `16.0`

Размер апертуры камеры, измеряемый в f-ступенях. F-ступень — это безразмерное отношение фокусного расстояния камеры к диаметру апертуры. Высокая настройка апертуры приведет к меньшей апертуре, что приведет к более тусклому изображению и более четкому фокусу. Низкая настройка апертуры приведет к широкой апертуре, которая пропускает больше света, что приведет к более яркому, менее сфокусированному изображению. Значение по умолчанию подходит для наружного освещения в дневное время (т. е. для использования с [DirectionalLight3D](type-DirectionalLight3D.md) по умолчанию), для внутреннего освещения более подходящим является значение от 2 до 4.
Доступно только при включенном `ProjectSettings.rendering/lights_and_shadows/use_physical_light_units`.

<a id="entry-3733805c48c8d0"></a>

### `exposure_shutter_speed`

Тип `float` · Запись `set_shutter_speed` · Чтение `get_shutter_speed` · По умолчанию `100.0`

Время открытия и закрытия затвора, оцениваемое как `1 / shutter_speed` секунд. Более высокое значение допускает меньше света (что приводит к более темному изображению), а более низкое значение допускает больше света (что приводит к более яркому изображению).
Доступно только при включенном `ProjectSettings.rendering/lights_and_shadows/use_physical_light_units`.

<a id="entry-ad88b76f9aa997"></a>

### `frustum_far`

Тип `float` · Запись `set_far` · Чтение `get_far` · По умолчанию `4000.0`

Переопределить значение для `Camera3D.far`. Используется внутренне при расчете глубины резкости. При присоединении к [Camera3D](type-Camera3D.md) в качестве его `Camera3D.attributes` переопределит свойство `Camera3D.far`.

<a id="entry-bf31b202e34e53"></a>

### `frustum_focal_length`

Тип `float` · Запись `set_focal_length` · Чтение `get_focal_length` · По умолчанию `35.0`

Расстояние между объективом камеры и апертурой камеры, измеряется в миллиметрах. Управляет полем зрения и глубиной резкости. Большее фокусное расстояние приведет к меньшему полю зрения и меньшей глубине резкости, что означает, что меньше объектов будет в фокусе. Меньшее фокусное расстояние приведет к более широкому полю зрения и большей глубине резкости, что означает, что больше объектов будет в фокусе. При присоединении к [Camera3D](type-Camera3D.md) в качестве его `Camera3D.attributes` он переопределит свойство `Camera3D.fov` и свойство `Camera3D.keep_aspect`.

<a id="entry-62dcf0eac0815e"></a>

### `frustum_focus_distance`

Тип `float` · Запись `set_focus_distance` · Чтение `get_focus_distance` · По умолчанию `10.0`

Расстояние от камеры до объекта, который будет в фокусе, измеряется в метрах. Внутренне это будет ограничено как минимум на 1 миллиметр больше, чем `frustum_focal_length`.

<a id="entry-f4fcfe0ab4da13"></a>

### `frustum_near`

Тип `float` · Запись `set_near` · Чтение `get_near` · По умолчанию `0.05`

Переопределяет значение для `Camera3D.near`. Используется внутренне при расчете глубины резкости. При присоединении к [Camera3D](type-Camera3D.md) в качестве его `Camera3D.attributes` переопределяет свойство `Camera3D.near`.

## Дополнительные методы в дампе Windows

<a id="entry-14c05ffca40e43"></a>

### `set_aperture(aperture: float) → void`

[camera_attributes.cpp, строка 323](../source/scene/d8ac147417d7e3.html#f41)

Записывает значение свойства `exposure_aperture`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-5afb985053c5f3"></a>

### `get_aperture() → float`

[camera_attributes.cpp, строка 329](../source/scene/d8ac147417d7e3.html#f42)

Возвращает значение свойства `exposure_aperture`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-bb93185041266f"></a>

### `set_shutter_speed(shutter_speed: float) → void`

[camera_attributes.cpp, строка 333](../source/scene/d8ac147417d7e3.html#f43)

Записывает значение свойства `exposure_shutter_speed`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-f8849cd9d79ca4"></a>

### `get_shutter_speed() → float`

[camera_attributes.cpp, строка 338](../source/scene/d8ac147417d7e3.html#f44)

Возвращает значение свойства `exposure_shutter_speed`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-05ca1e98bf979c"></a>

### `set_focal_length(focal_length: float) → void`

[camera_attributes.cpp, строка 342](../source/scene/d8ac147417d7e3.html#f45)

Записывает значение свойства `frustum_focal_length`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-bd6095636cf383"></a>

### `get_focal_length() → float`

[camera_attributes.cpp, строка 348](../source/scene/d8ac147417d7e3.html#f46)

Возвращает значение свойства `frustum_focal_length`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-5752fb2df89833"></a>

### `set_focus_distance(focus_distance: float) → void`

[camera_attributes.cpp, строка 352](../source/scene/d8ac147417d7e3.html#f47)

Записывает значение свойства `frustum_focus_distance`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-6f63570fba286d"></a>

### `get_focus_distance() → float`

[camera_attributes.cpp, строка 357](../source/scene/d8ac147417d7e3.html#f48)

Возвращает значение свойства `frustum_focus_distance`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-f50fb4afd1847c"></a>

### `set_near(near: float) → void`

[camera_attributes.cpp, строка 361](../source/scene/d8ac147417d7e3.html#f49)

Записывает значение свойства `frustum_near`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-c4c19a7c3689e7"></a>

### `get_near() → float`

[camera_attributes.cpp, строка 367](../source/scene/d8ac147417d7e3.html#f50)

Возвращает значение свойства `frustum_near`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-7ae63205a7ec6a"></a>

### `set_far(far: float) → void`

[camera_attributes.cpp, строка 371](../source/scene/d8ac147417d7e3.html#f51)

Записывает значение свойства `frustum_far`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-bb3cf231f41983"></a>

### `get_far() → float`

[camera_attributes.cpp, строка 377](../source/scene/d8ac147417d7e3.html#f52)

Возвращает значение свойства `frustum_far`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-2ad7fa5bf5c536"></a>

### `set_auto_exposure_max_exposure_value(exposure_value_max: float) → void`

[camera_attributes.cpp, строка 438](../source/scene/d8ac147417d7e3.html#f58)

Записывает значение свойства `auto_exposure_max_exposure_value`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-8ebc50df8fcf1b"></a>

### `get_auto_exposure_max_exposure_value() → float`

[camera_attributes.cpp, строка 443](../source/scene/d8ac147417d7e3.html#f59)

Возвращает значение свойства `auto_exposure_max_exposure_value`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-e9ace9b22862ba"></a>

### `set_auto_exposure_min_exposure_value(exposure_value_min: float) → void`

[camera_attributes.cpp, строка 429](../source/scene/d8ac147417d7e3.html#f56)

Записывает значение свойства `auto_exposure_min_exposure_value`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-45ff38ea53b776"></a>

### `get_auto_exposure_min_exposure_value() → float`

[camera_attributes.cpp, строка 434](../source/scene/d8ac147417d7e3.html#f57)

Возвращает значение свойства `auto_exposure_min_exposure_value`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/resources/camera_attributes.cpp](../source/scene/d8ac147417d7e3.html)
