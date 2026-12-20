# Sky

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/Sky.xml)

Определяет фон трехмерной среды с помощью [Material](type-Material.md).

Класс [Sky](type-Sky.md) использует [Material](type-Material.md) для визуализации фона трехмерной среды и света, который она излучает, путем обновления кубических карт отражения/сияния.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Свойства

<a id="entry-37f2532c533f3e"></a>

### `process_mode`

Тип `int` · Запись `set_process_mode` · Чтение `get_process_mode` · Перечисление `Sky.ProcessMode` · По умолчанию `0`

Метод генерации карты сияния из неба. Карта сияния представляет собой кубическую карту с все более размытыми версиями неба, соответствующими различным уровням шероховатости. Карты сияния могут быть дорогими для расчета.

<a id="entry-d2f3c8fd406ed0"></a>

### `radiance_size`

Тип `int` · Запись `set_radiance_size` · Чтение `get_radiance_size` · Перечисление `Sky.RadianceSize` · По умолчанию `3`

Размер карты сияния [Sky](type-Sky.md). Чем больше размер карты сияния, тем более подробным будет освещение от [Sky](type-Sky.md).
**Примечание:** У некоторого оборудования могут возникнуть проблемы с более высокими размерами сияния, особенно `RADIANCE_SIZE_512` и выше. Используйте такие высокие значения только на высокопроизводительном оборудовании.

<a id="entry-b8a4bf25af8ec2"></a>

### `sky_material`

Тип `Material` · Запись `set_material` · Чтение `get_material`

[Material](type-Material.md) используется для рисования фона. Может быть [PanoramaSkyMaterial](type-PanoramaSkyMaterial.md), [ProceduralSkyMaterial](type-ProceduralSkyMaterial.md), [PhysicalSkyMaterial](type-PhysicalSkyMaterial.md) или даже [ShaderMaterial](type-ShaderMaterial.md), если вы хотите использовать свой собственный шейдер.

## Константы и перечисления

<a id="entry-97dfae26bf8302"></a>

### `RADIANCE_SIZE_32`

Значение `0` · Перечисление `RadianceSize`

Размер текстуры Radiance составляет 32×32 пикселя.

<a id="entry-78f09a29e81e9c"></a>

### `RADIANCE_SIZE_64`

Значение `1` · Перечисление `RadianceSize`

Размер текстуры Radiance составляет 64×64 пикселя.

<a id="entry-9a4365007e831b"></a>

### `RADIANCE_SIZE_128`

Значение `2` · Перечисление `RadianceSize`

Размер текстуры Radiance составляет 128×128 пикселей.

<a id="entry-40ebc997e82537"></a>

### `RADIANCE_SIZE_256`

Значение `3` · Перечисление `RadianceSize`

Размер текстуры Radiance составляет 256×256 пикселей.

<a id="entry-05a8be67294025"></a>

### `RADIANCE_SIZE_512`

Значение `4` · Перечисление `RadianceSize`

Размер текстуры Radiance составляет 512×512 пикселей.

<a id="entry-a7ede8796f8419"></a>

### `RADIANCE_SIZE_1024`

Значение `5` · Перечисление `RadianceSize`

Размер текстуры Radiance составляет 1024×1024 пикселей.

<a id="entry-9f7468dfe34fb6"></a>

### `RADIANCE_SIZE_2048`

Значение `6` · Перечисление `RadianceSize`

Размер текстуры Radiance составляет 2048×2048 пикселей.

<a id="entry-a12564edd42341"></a>

### `RADIANCE_SIZE_MAX`

Значение `7` · Перечисление `RadianceSize`

Представляет размер перечисления `RadianceSize`.

<a id="entry-05cd620d9b088e"></a>

### `PROCESS_MODE_AUTOMATIC`

Значение `0` · Перечисление `ProcessMode`

Автоматически выбирает подходящий режим обработки на основе вашего шейдера неба. Если ваш шейдер использует `TIME` или `POSITION`, это будет использовать `PROCESS_MODE_REALTIME`. Если ваш шейдер использует любую из переменных `LIGHT_*` или любые пользовательские униформы, это будет использовать `PROCESS_MODE_INCREMENTAL`. В противном случае это по умолчанию `PROCESS_MODE_QUALITY`.

<a id="entry-c8713a4ea89dd1"></a>

### `PROCESS_MODE_QUALITY`

Значение `1` · Перечисление `ProcessMode`

Использует выборку важности высокого качества для обработки карты сияния. В целом, это приводит к гораздо более высокому качеству, чем `PROCESS_MODE_REALTIME`, но генерация занимает гораздо больше времени. Это не следует использовать, если вы планируете изменять небо во время выполнения. Если вы обнаружите, что отражение недостаточно размыто и показывает искры или светлячков, попробуйте увеличить `ProjectSettings.rendering/reflections/sky_reflections/ggx_samples`.

<a id="entry-1e4337b38df113"></a>

### `PROCESS_MODE_INCREMENTAL`

Значение `2` · Перечисление `ProcessMode`

Использует ту же выборку высокого качества важности для обработки карты сияния, что и `PROCESS_MODE_QUALITY`, но обновляет в течение нескольких кадров. Количество кадров определяется `ProjectSettings.rendering/reflections/sky_reflections/roughness_layers`. Используйте это, когда вам нужны карты сияния самого высокого качества, но у вас есть небо, которое медленно обновляется.

<a id="entry-79e80ee2468cd9"></a>

### `PROCESS_MODE_REALTIME`

Значение `3` · Перечисление `ProcessMode`

Использует алгоритм быстрой фильтрации для обработки карты сияния. В целом это приводит к снижению качества, но существенному ускорению времени выполнения. Если вам нужно лучшее качество, но при этом нужно обновлять небо в каждом кадре, рассмотрите возможность включения `ProjectSettings.rendering/reflections/sky_reflections/fast_filter_high_quality`.
**Примечание:** Алгоритм быстрой фильтрации ограничен кубическими картами 256×256, поэтому `radiance_size` должен быть установлен на `RADIANCE_SIZE_256`. В противном случае выводится предупреждение, а переопределенный размер сияния игнорируется.

## Дополнительные методы в дампе Windows

<a id="entry-8ab7e9181bbdf9"></a>

### `set_radiance_size(size: enum::Sky.RadianceSize) → void`

[sky.cpp, строка 36](../source/scene/57a2e7b583506f.html#f0) · [sky.cpp, строка 586](../source/servers/3993d4ff0f389c.html#f17)

Записывает значение свойства `radiance_size`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-319f7a8376842c"></a>

### `get_radiance_size() → enum::Sky.RadianceSize`

[sky.cpp, строка 46](../source/scene/57a2e7b583506f.html#f1) · [sky.cpp, строка 607](../source/servers/3993d4ff0f389c.html#f18)

Возвращает значение свойства `radiance_size`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-d3706e747cbc03"></a>

### `set_process_mode(mode: enum::Sky.ProcessMode) → void`

[sky.cpp, строка 50](../source/scene/57a2e7b583506f.html#f2)

Записывает значение свойства `process_mode`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-11d4593263c306"></a>

### `get_process_mode() → enum::Sky.ProcessMode`

[sky.cpp, строка 55](../source/scene/57a2e7b583506f.html#f3)

Возвращает значение свойства `process_mode`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-b8b5cf9b53851f"></a>

### `set_material(material: Material) → void`

[sky.cpp, строка 59](../source/scene/57a2e7b583506f.html#f4) · [sky.cpp, строка 632](../source/servers/3993d4ff0f389c.html#f20)

Записывает значение свойства `sky_material`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-e34fd8c08bb4b5"></a>

### `get_material() → Material`

[sky.cpp, строка 68](../source/scene/57a2e7b583506f.html#f5)

Возвращает значение свойства `sky_material`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/resources/sky.cpp](../source/scene/57a2e7b583506f.html)
