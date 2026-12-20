# CameraAttributesPractical

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [CameraAttributes](type-CameraAttributes.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/CameraAttributesPractical.xml)

Настройки камеры в удобном формате.

Управляет атрибутами камеры, такими как автоматическая экспозиция, глубина резкости и переопределение экспозиции.
При использовании в [WorldEnvironment](type-WorldEnvironment.md) он предоставляет настройки по умолчанию для экспозиции, автоматической экспозиции и глубины резкости, которые будут использоваться всеми камерами без собственных [CameraAttributes](type-CameraAttributes.md), включая камеру редактора. При использовании в [Camera3D](type-Camera3D.md) он переопределит любые [CameraAttributes](type-CameraAttributes.md), установленные в [WorldEnvironment](type-WorldEnvironment.md). При использовании в [VoxelGI](type-VoxelGI.md) или [LightmapGI](type-LightmapGI.md) будут использоваться только настройки экспозиции.
**Примечание:** Размытие глубины резкости поддерживается только в методах рендеринга Forward+ и Mobile, но не в Compatibility.
**Примечание:** Автоматическая экспозиция поддерживается только в методе рендеринга Forward+, но не в Mobile или Compatibility.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Свойства

<a id="entry-ecbed1ee546cba"></a>

### `auto_exposure_max_sensitivity`

Тип `float` · Запись `set_auto_exposure_max_sensitivity` · Чтение `get_auto_exposure_max_sensitivity` · По умолчанию `800.0`

Максимальная чувствительность (в ISO), используемая при расчете автоэкспозиции. При расчете средней яркости сцены цветовые значения будут ограничены по крайней мере этим значением. Это ограничивает автоэкспозицию от экспонирования ниже определенной яркости, что приводит к точке отсечения, в которой сцена останется яркой.

<a id="entry-02fd21f813d26b"></a>

### `auto_exposure_min_sensitivity`

Тип `float` · Запись `set_auto_exposure_min_sensitivity` · Чтение `get_auto_exposure_min_sensitivity` · По умолчанию `0.0`

Минимальная чувствительность (в ISO), используемая при расчете автоэкспозиции. При расчете средней яркости сцены цветовые значения будут ограничены по крайней мере этим значением. Это ограничивает автоэкспозицию от экспонирования выше определенной яркости, что приводит к точке отсечения, в которой сцена останется темной.

<a id="entry-3e5227ed49eb0c"></a>

### `dof_blur_amount`

Тип `float` · Запись `set_dof_blur_amount` · Чтение `get_dof_blur_amount` · По умолчанию `0.1`

Устанавливает максимальное количество размытия. При использовании физически обоснованных значений размытия будет действовать как множитель. Высокие значения приводят к увеличению количества размытия, но могут быть намного более затратными для расчета. Лучше всего поддерживать это значение как можно ниже для данного стиля искусства.

<a id="entry-856a5f02630517"></a>

### `dof_blur_far_distance`

Тип `float` · Запись `set_dof_blur_far_distance` · Чтение `get_dof_blur_far_distance` · По умолчанию `10.0`

Объекты, находящиеся дальше от [Camera3D](type-Camera3D.md) на эту величину, будут размыты эффектом глубины резкости. Измеряется в метрах.

<a id="entry-c2d198f191d708"></a>

### `dof_blur_far_enabled`

Тип `bool` · Запись `set_dof_blur_far_enabled` · Чтение `is_dof_blur_far_enabled` · По умолчанию `false`

Включает размытие глубины резкости для объектов, находящихся дальше, чем `dof_blur_far_distance`. Сила размытия контролируется `dof_blur_amount` и модулируется `dof_blur_far_transition`.
**Примечание:** Размытие глубины резкости поддерживается только в методах рендеринга Forward+ и Mobile, но не Compatibility.
**Примечание:** Размытие глубины резкости не поддерживается на окнах просмотра с прозрачным фоном (где `Viewport.transparent_bg` имеет значение `true`).

<a id="entry-2414a0bb47f156"></a>

### `dof_blur_far_transition`

Тип `float` · Запись `set_dof_blur_far_transition` · Чтение `get_dof_blur_far_transition` · По умолчанию `5.0`

При положительном значении расстояние, на котором (начиная с `dof_blur_far_distance`) эффект размытия будет масштабироваться от 0 до `dof_blur_amount`. При отрицательном значении используется физически обоснованное масштабирование, поэтому эффект глубины резкости будет масштабироваться от 0 при `dof_blur_far_distance` и будет увеличиваться физически точным образом по мере удаления объектов от [Camera3D](type-Camera3D.md).

<a id="entry-c96bb8fe7d93d1"></a>

### `dof_blur_near_distance`

Тип `float` · Запись `set_dof_blur_near_distance` · Чтение `get_dof_blur_near_distance` · По умолчанию `2.0`

Объекты, расположенные ближе к [Camera3D](type-Camera3D.md) на эту величину, будут размыты эффектом глубины резкости. Измеряется в метрах.

<a id="entry-b763472a202986"></a>

### `dof_blur_near_enabled`

Тип `bool` · Запись `set_dof_blur_near_enabled` · Чтение `is_dof_blur_near_enabled` · По умолчанию `false`

Включает размытие глубины резкости для объектов ближе, чем `dof_blur_near_distance`. Сила размытия контролируется `dof_blur_amount` и модулируется `dof_blur_near_transition`.
**Примечание:** Размытие глубины резкости поддерживается только в методах рендеринга Forward+ и Mobile, но не Compatibility.
**Примечание:** Размытие глубины резкости не поддерживается на окнах просмотра с прозрачным фоном (где `Viewport.transparent_bg` имеет значение `true`).

<a id="entry-a5bd2ac88d608d"></a>

### `dof_blur_near_transition`

Тип `float` · Запись `set_dof_blur_near_transition` · Чтение `get_dof_blur_near_transition` · По умолчанию `1.0`

При положительном значении расстояние, на котором эффект размытия будет масштабироваться от 0 до `dof_blur_amount`, заканчиваясь на `dof_blur_near_distance`. При отрицательном значении используется физически обоснованное масштабирование, поэтому эффект глубины резкости будет масштабироваться от 0 до `dof_blur_near_distance` и будет увеличиваться физически точным образом по мере приближения объектов к [Camera3D](type-Camera3D.md).

## Дополнительные методы в дампе Windows

<a id="entry-86815a6b5da2b1"></a>

### `set_dof_blur_far_enabled(enabled: bool) → void`

[camera_attributes.cpp, строка 151](../source/scene/d8ac147417d7e3.html#f16)

Записывает значение свойства `dof_blur_far_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-0e3fe13a7135d1"></a>

### `is_dof_blur_far_enabled() → bool`

[camera_attributes.cpp, строка 157](../source/scene/d8ac147417d7e3.html#f17)

Возвращает значение свойства `dof_blur_far_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-7b54e698ad4100"></a>

### `set_dof_blur_far_distance(distance: float) → void`

[camera_attributes.cpp, строка 161](../source/scene/d8ac147417d7e3.html#f18)

Записывает значение свойства `dof_blur_far_distance`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-8d1410d987c353"></a>

### `get_dof_blur_far_distance() → float`

[camera_attributes.cpp, строка 166](../source/scene/d8ac147417d7e3.html#f19)

Возвращает значение свойства `dof_blur_far_distance`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-f429ccc8bd833a"></a>

### `set_dof_blur_far_transition(distance: float) → void`

[camera_attributes.cpp, строка 170](../source/scene/d8ac147417d7e3.html#f20)

Записывает значение свойства `dof_blur_far_transition`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-9c7dc0bc8b852c"></a>

### `get_dof_blur_far_transition() → float`

[camera_attributes.cpp, строка 175](../source/scene/d8ac147417d7e3.html#f21)

Возвращает значение свойства `dof_blur_far_transition`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-6da15b5d3f38c4"></a>

### `set_dof_blur_near_enabled(enabled: bool) → void`

[camera_attributes.cpp, строка 179](../source/scene/d8ac147417d7e3.html#f22)

Записывает значение свойства `dof_blur_near_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a1abae8eefd0fb"></a>

### `is_dof_blur_near_enabled() → bool`

[camera_attributes.cpp, строка 185](../source/scene/d8ac147417d7e3.html#f23)

Возвращает значение свойства `dof_blur_near_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-3c4c0b1cccd1b2"></a>

### `set_dof_blur_near_distance(distance: float) → void`

[camera_attributes.cpp, строка 189](../source/scene/d8ac147417d7e3.html#f24)

Записывает значение свойства `dof_blur_near_distance`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-388f4cdd4fd5f4"></a>

### `get_dof_blur_near_distance() → float`

[camera_attributes.cpp, строка 194](../source/scene/d8ac147417d7e3.html#f25)

Возвращает значение свойства `dof_blur_near_distance`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-0da5d2d5448ea8"></a>

### `set_dof_blur_near_transition(distance: float) → void`

[camera_attributes.cpp, строка 198](../source/scene/d8ac147417d7e3.html#f26)

Записывает значение свойства `dof_blur_near_transition`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-968c55735a93f4"></a>

### `get_dof_blur_near_transition() → float`

[camera_attributes.cpp, строка 203](../source/scene/d8ac147417d7e3.html#f27)

Возвращает значение свойства `dof_blur_near_transition`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-145c15f913023d"></a>

### `set_dof_blur_amount(amount: float) → void`

[camera_attributes.cpp, строка 207](../source/scene/d8ac147417d7e3.html#f28)

Записывает значение свойства `dof_blur_amount`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-92c052b66ddca2"></a>

### `get_dof_blur_amount() → float`

[camera_attributes.cpp, строка 212](../source/scene/d8ac147417d7e3.html#f29)

Возвращает значение свойства `dof_blur_amount`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-6219d88bd28783"></a>

### `set_auto_exposure_max_sensitivity(max_sensitivity: float) → void`

[camera_attributes.cpp, строка 241](../source/scene/d8ac147417d7e3.html#f34)

Записывает значение свойства `auto_exposure_max_sensitivity`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-dcab9050db6ec9"></a>

### `get_auto_exposure_max_sensitivity() → float`

[camera_attributes.cpp, строка 246](../source/scene/d8ac147417d7e3.html#f35)

Возвращает значение свойства `auto_exposure_max_sensitivity`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-5400b0588216cc"></a>

### `set_auto_exposure_min_sensitivity(min_sensitivity: float) → void`

[camera_attributes.cpp, строка 232](../source/scene/d8ac147417d7e3.html#f32)

Записывает значение свойства `auto_exposure_min_sensitivity`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-04286d26bd25aa"></a>

### `get_auto_exposure_min_sensitivity() → float`

[camera_attributes.cpp, строка 237](../source/scene/d8ac147417d7e3.html#f33)

Возвращает значение свойства `auto_exposure_min_sensitivity`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/resources/camera_attributes.cpp](../source/scene/d8ac147417d7e3.html)
