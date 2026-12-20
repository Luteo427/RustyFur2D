# CameraAttributes

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/CameraAttributes.xml)

Родительский класс для настроек камеры.

Управляет атрибутами камеры, такими как глубина резкости и переопределение экспозиции.
При использовании в [WorldEnvironment](type-WorldEnvironment.md) он предоставляет настройки по умолчанию для экспозиции, автоэкспозиции и глубины резкости, которые будут использоваться всеми камерами без их собственных [CameraAttributes](type-CameraAttributes.md), включая камеру редактора. При использовании в [Camera3D](type-Camera3D.md) он переопределяет любые [CameraAttributes](type-CameraAttributes.md), установленные в [WorldEnvironment](type-WorldEnvironment.md). При использовании в [VoxelGI](type-VoxelGI.md) или [LightmapGI](type-LightmapGI.md) будут использоваться только настройки экспозиции.
См. также [Environment](type-Environment.md) для общих настроек 3D-среды.
Это чисто виртуальный класс, который наследуется [CameraAttributesPhysical](type-CameraAttributesPhysical.md) и [CameraAttributesPractical](type-CameraAttributesPractical.md).

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Свойства

<a id="entry-2e35b418ee0f05"></a>

### `auto_exposure_enabled`

Тип `bool` · Запись `set_auto_exposure_enabled` · Чтение `is_auto_exposure_enabled` · По умолчанию `false`

Если `true`, включается режим автоматической экспозиции тонального отображения рендерера сцены. Если `true`, рендерер автоматически определит настройку экспозиции, чтобы адаптироваться к освещению сцены и наблюдаемому свету.
**Примечание:** Автоматическая экспозиция поддерживается только в методе рендеринга Forward+, а не в мобильном режиме или режиме совместимости.

<a id="entry-daac1a4cf68153"></a>

### `auto_exposure_scale`

Тип `float` · Запись `set_auto_exposure_scale` · Чтение `get_auto_exposure_scale` · По умолчанию `0.4`

Масштаб эффекта автоэкспозиции. Влияет на интенсивность автоэкспозиции.

<a id="entry-c3e90869e29337"></a>

### `auto_exposure_speed`

Тип `float` · Запись `set_auto_exposure_speed` · Чтение `get_auto_exposure_speed` · По умолчанию `0.5`

Скорость эффекта автоэкспозиции. Влияет на время, необходимое камере для выполнения автоэкспозиции.

<a id="entry-b4d455923d6ac6"></a>

### `exposure_multiplier`

Тип `float` · Запись `set_exposure_multiplier` · Чтение `get_exposure_multiplier` · По умолчанию `1.0`

Множитель для величины экспозиции. Более высокое значение дает более яркое изображение.

<a id="entry-17a55cdee921d8"></a>

### `exposure_sensitivity`

Тип `float` · Запись `set_exposure_sensitivity` · Чтение `get_exposure_sensitivity` · По умолчанию `100.0`

Чувствительность сенсоров камеры, измеряемая в ISO. Более высокая чувствительность приводит к более яркому изображению.
Если `auto_exposure_enabled` имеет значение `true`, это можно использовать как метод компенсации экспозиции, удвоение значения увеличит значение экспозиции (измеряемое в EV100) на 1 ступень.
**Примечание:** Доступно только при включенном `ProjectSettings.rendering/lights_and_shadows/use_physical_light_units`.

## Дополнительные методы в дампе Windows

<a id="entry-c63d87e331f4ab"></a>

### `set_exposure_multiplier(multiplier: float) → void`

[camera_attributes.cpp, строка 39](../source/scene/d8ac147417d7e3.html#f0)

Записывает значение свойства `exposure_multiplier`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-752be6bb668dd8"></a>

### `get_exposure_multiplier() → float`

[camera_attributes.cpp, строка 45](../source/scene/d8ac147417d7e3.html#f1)

Возвращает значение свойства `exposure_multiplier`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-428f2253c9e500"></a>

### `set_exposure_sensitivity(sensitivity: float) → void`

[camera_attributes.cpp, строка 49](../source/scene/d8ac147417d7e3.html#f2)

Записывает значение свойства `exposure_sensitivity`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-356464b051a3e2"></a>

### `get_exposure_sensitivity() → float`

[camera_attributes.cpp, строка 55](../source/scene/d8ac147417d7e3.html#f3)

Возвращает значение свойства `exposure_sensitivity`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-2c1c730a15f860"></a>

### `set_auto_exposure_enabled(enabled: bool) → void`

[camera_attributes.cpp, строка 69](../source/scene/d8ac147417d7e3.html#f5)

Записывает значение свойства `auto_exposure_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-e6bc76071ff514"></a>

### `is_auto_exposure_enabled() → bool`

[camera_attributes.cpp, строка 75](../source/scene/d8ac147417d7e3.html#f6)

Возвращает значение свойства `auto_exposure_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-75dc9e274ac00c"></a>

### `set_auto_exposure_speed(exposure_speed: float) → void`

[camera_attributes.cpp, строка 79](../source/scene/d8ac147417d7e3.html#f7)

Записывает значение свойства `auto_exposure_speed`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-3186591b68effd"></a>

### `get_auto_exposure_speed() → float`

[camera_attributes.cpp, строка 84](../source/scene/d8ac147417d7e3.html#f8)

Возвращает значение свойства `auto_exposure_speed`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-51761cb2c0498a"></a>

### `set_auto_exposure_scale(exposure_grey: float) → void`

[camera_attributes.cpp, строка 88](../source/scene/d8ac147417d7e3.html#f9)

Записывает значение свойства `auto_exposure_scale`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-233111c0bfbbb3"></a>

### `get_auto_exposure_scale() → float`

[camera_attributes.cpp, строка 93](../source/scene/d8ac147417d7e3.html#f10)

Возвращает значение свойства `auto_exposure_scale`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/resources/camera_attributes.cpp](../source/scene/d8ac147417d7e3.html)
- [scene/resources/camera_attributes.h](../source/scene/8be39bbd3f4718.html)
