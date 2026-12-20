# WorldEnvironment

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/WorldEnvironment.xml)

Свойства среды по умолчанию для всей сцены (эффекты постобработки, настройки освещения и фона).

Узел [WorldEnvironment](type-WorldEnvironment.md) используется для настройки [Environment](type-Environment.md) по умолчанию для сцены.
Параметры, определенные в [WorldEnvironment](type-WorldEnvironment.md), могут быть переопределены узлом [Environment](type-Environment.md), установленным на текущем [Camera3D](type-Camera3D.md). Кроме того, в данной сцене одновременно может быть создан только один [WorldEnvironment](type-WorldEnvironment.md).
[WorldEnvironment](type-WorldEnvironment.md) позволяет пользователю указывать параметры освещения по умолчанию (например, окружающее освещение), различные эффекты постобработки (например, SSAO, DOF, Tonemapping) и способ рисования фона (например, сплошной цвет, skybox). Обычно они добавляются для улучшения реализма/цветового баланса сцены.

core · Создание экземпляра через ClassDB доступно

## Руководства

- [Environment and post-processing](../manual/tutorials/3d/environment_and_post_processing.html)
- [3D Material Testers Demo](https://godotengine.org/asset-library/asset/2742)
- [Third Person Shooter (TPS) Demo](https://godotengine.org/asset-library/asset/2710)

## Свойства

<a id="entry-6334de21b8b230"></a>

### `camera_attributes`

Тип `CameraAttributes` · Запись `set_camera_attributes` · Чтение `get_camera_attributes`

Ресурс [CameraAttributes](type-CameraAttributes.md) по умолчанию, который следует использовать, если для [Camera3D](type-Camera3D.md) ничего не установлено.

<a id="entry-d040c8ac52c302"></a>

### `compositor`

Тип `Compositor` · Запись `set_compositor` · Чтение `get_compositor`

Ресурс [Compositor](type-Compositor.md) по умолчанию, который следует использовать, если в [Camera3D](type-Camera3D.md) ничего не установлено.

<a id="entry-4457d974ce6a6f"></a>

### `environment`

Тип `Environment` · Запись `set_environment` · Чтение `get_environment`

Ресурс [Environment](type-Environment.md), используемый этим [WorldEnvironment](type-WorldEnvironment.md), определяющий свойства по умолчанию.

## Дополнительные методы в дампе Windows

<a id="entry-9697ae157c57e9"></a>

### `set_environment(env: Environment) → void`

[world_environment.cpp, строка 111](../source/scene/9dd4327c0e305f.html#f4)

Записывает значение свойства `environment`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-bd7e4be3324444"></a>

### `get_environment() → Environment`

[world_environment.cpp, строка 132](../source/scene/9dd4327c0e305f.html#f5)

Возвращает значение свойства `environment`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-616e003e2dc0d1"></a>

### `set_camera_attributes(camera_attributes: CameraAttributes) → void`

[world_environment.cpp, строка 136](../source/scene/9dd4327c0e305f.html#f6)

Записывает значение свойства `camera_attributes`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-afa2cdb1289023"></a>

### `get_camera_attributes() → CameraAttributes`

[world_environment.cpp, строка 157](../source/scene/9dd4327c0e305f.html#f7)

Возвращает значение свойства `camera_attributes`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-b88e16c873bc83"></a>

### `set_compositor(compositor: Compositor) → void`

[world_environment.cpp, строка 161](../source/scene/9dd4327c0e305f.html#f8)

Записывает значение свойства `compositor`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-ed10a8f606a5fb"></a>

### `get_compositor() → Compositor`

[world_environment.cpp, строка 182](../source/scene/9dd4327c0e305f.html#f9)

Возвращает значение свойства `compositor`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/3d/world_environment.cpp](../source/scene/9dd4327c0e305f.html)
