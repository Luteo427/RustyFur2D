# NoiseTexture2D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Texture2D](type-Texture2D.md) → [Texture](type-Texture.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/noise/doc_classes/NoiseTexture2D.xml)

2D-текстура, заполненная шумом, созданным объектом [Noise](type-Noise.md).

Использует библиотеку [FastNoiseLite](type-FastNoiseLite.md) или другие генераторы шума для заполнения данных текстуры нужного вам размера. [NoiseTexture2D](type-NoiseTexture2D.md) также может генерировать текстуры карты нормалей.
Класс использует [Thread](type-Thread.md) для внутренней генерации данных текстуры, поэтому `Texture2D.get_image` может возвращать `null`, если процесс генерации еще не завершен. В этом случае вам нужно дождаться генерации текстуры, прежде чем обращаться к изображению и сгенерированным байтовым данным:


```
var texture = NoiseTexture2D.new()
texture.noise = FastNoiseLite.new()
await texture.changed
var image = texture.get_image()
var data = image.get_data()
```

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Свойства

<a id="entry-805895063160d3"></a>

### `as_normal_map`

Тип `bool` · Запись `set_as_normal_map` · Чтение `is_normal_map` · По умолчанию `false`

Если `true`, результирующая текстура содержит карту нормалей, созданную из исходного шума, интерпретируемого как карта рельефа.

<a id="entry-e4bd1153416b04"></a>

### `bump_strength`

Тип `float` · Запись `set_bump_strength` · Чтение `get_bump_strength` · По умолчанию `8.0`

Сила карт рельефа, используемых в этой текстуре. Более высокое значение сделает карты рельефа больше, а более низкое значение сделает их мягче.

<a id="entry-0fd212282a394e"></a>

### `color_ramp`

Тип `Gradient` · Запись `set_color_ramp` · Чтение `get_color_ramp`

[Gradient](type-Gradient.md), который используется для сопоставления яркости каждого пикселя со значением цвета.

<a id="entry-e5264d60f654bc"></a>

### `generate_mipmaps`

Тип `bool` · Запись `set_generate_mipmaps` · Чтение `is_generating_mipmaps` · По умолчанию `true`

Определяет, генерируются ли mip-карты для этой текстуры. Включение этого параметра приводит к уменьшению сглаживания текстур на расстоянии, за счет увеличения использования памяти примерно на 33% и увеличения времени генерации текстуры шума.
**Примечание:** `generate_mipmaps` требует включения фильтрации mip-карт на материале с использованием [NoiseTexture2D](type-NoiseTexture2D.md), чтобы иметь эффект.

<a id="entry-9bd173d2272e61"></a>

### `height`

Тип `int` · Запись `set_height` · Чтение `get_height` · По умолчанию `512`

Высота сгенерированной текстуры (в пикселях).

<a id="entry-f495cbb12b017b"></a>

### `in_3d_space`

Тип `bool` · Запись `set_in_3d_space` · Чтение `is_in_3d_space` · По умолчанию `false`

Определяет, вычисляется ли шумовое изображение в трехмерном пространстве. Может привести к снижению контрастности.

<a id="entry-ad55822fa9c1ba"></a>

### `invert`

Тип `bool` · Запись `set_invert` · Чтение `get_invert` · По умолчанию `false`

Если `true`, инвертирует текстуру шума. Белый становится черным, черный становится белым.

<a id="entry-02f937792caa7c"></a>

### `noise`

Тип `Noise` · Запись `set_noise` · Чтение `get_noise`

Экземпляр объекта [Noise](type-Noise.md).

<a id="entry-832f59fb796420"></a>

### `normalize`

Тип `bool` · Запись `set_normalize` · Чтение `is_normalized` · По умолчанию `true`

Если `true`, шумовое изображение, поступающее от генератора шума, нормализуется в диапазоне от `0.0` до `1.0`.
Отключение нормализации может повлиять на контрастность и позволит создавать неповторяющиеся мозаичные текстуры шума.

<a id="entry-ecdfbb0de29ed2"></a>

### `resource_local_to_scene`

Тип `bool` · Запись `set_local_to_scene` · Чтение `is_local_to_scene` · Переопределяет `Resource` · По умолчанию `false`

Свойство унаследовано от [Resource](type-Resource.md). Здесь приведено значение для NoiseTexture2D.

Если `true`, ресурс дублируется для каждого экземпляра всех сцен, использующих его. Во время выполнения ресурс может быть изменен в одной сцене, не влияя на другие экземпляры (см. `PackedScene.instantiate`).
**Примечание:** Изменение этого свойства во время выполнения не влияет на уже созданные дублирующие ресурсы.

<a id="entry-b75a2fa275ffbf"></a>

### `seamless`

Тип `bool` · Запись `set_seamless` · Чтение `get_seamless` · По умолчанию `false`

Если `true`, бесшовная текстура запрашивается из ресурса [Noise](type-Noise.md).
**Примечание:** Бесшовные текстуры шума могут генерироваться дольше и/или иметь меньшую контрастность по сравнению с небесшовным шумом в зависимости от используемого ресурса [Noise](type-Noise.md). Это связано с тем, что некоторые реализации используют более высокие измерения для создания бесшовного шума.
**Примечание:** Реализация [FastNoiseLite](type-FastNoiseLite.md) по умолчанию использует резервный путь для бесшовной генерации. Если использовать `width` или `height` ниже, чем по умолчанию, вам может потребоваться увеличить `seamless_blend_skirt`, чтобы сделать бесшовное смешивание более эффективным.

<a id="entry-96fe005d902798"></a>

### `seamless_blend_skirt`

Тип `float` · Запись `set_seamless_blend_skirt` · Чтение `get_seamless_blend_skirt` · По умолчанию `0.1`

Используется для реализации по умолчанию/резервного варианта создания бесшовной текстуры. Определяет расстояние, на котором смешиваются швы. Высокие значения могут привести к снижению детализации и контрастности. Дополнительные сведения см. в разделе [Noise](type-Noise.md).
**Примечание:** Если вы используете `width` или `height` ниже, чем по умолчанию, вам может потребоваться увеличить `seamless_blend_skirt`, чтобы сделать бесшовное смешивание более эффективным.

<a id="entry-4b9bfb2e646fa5"></a>

### `width`

Тип `int` · Запись `set_width` · Чтение `get_width` · По умолчанию `512`

Ширина сгенерированной текстуры (в пикселях).

## Дополнительные методы в дампе Windows

<a id="entry-6bc67f80791973"></a>

### `set_width(width: int) → void`

[noise_texture_2d.cpp, строка 246](../source/modules/343a926e673906.html#f13)

Записывает значение свойства `width`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-1e0e7b2f4a498f"></a>

### `set_height(height: int) → void`

[noise_texture_2d.cpp, строка 255](../source/modules/343a926e673906.html#f14)

Записывает значение свойства `height`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-585c6cea5dec6d"></a>

### `set_generate_mipmaps(invert: bool) → void`

[noise_texture_2d.cpp, строка 287](../source/modules/343a926e673906.html#f19)

Записывает значение свойства `generate_mipmaps`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-f2a02d31b27faf"></a>

### `is_generating_mipmaps() → bool`

[noise_texture_2d.cpp, строка 295](../source/modules/343a926e673906.html#f20)

Возвращает значение свойства `generate_mipmaps`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-f6e4a25af0a71d"></a>

### `set_noise(noise: Noise) → void`

[noise_texture_2d.cpp, строка 228](../source/modules/343a926e673906.html#f11)

Записывает значение свойства `noise`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-600f305244acb2"></a>

### `get_noise() → Noise`

[noise_texture_2d.cpp, строка 242](../source/modules/343a926e673906.html#f12)

Возвращает значение свойства `noise`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-61923e35c28423"></a>

### `set_color_ramp(gradient: Gradient) → void`

[noise_texture_2d.cpp, строка 352](../source/modules/343a926e673906.html#f29)

Записывает значение свойства `color_ramp`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-ea14cafc2e8f0b"></a>

### `get_color_ramp() → Gradient`

[noise_texture_2d.cpp, строка 378](../source/modules/343a926e673906.html#f32)

Возвращает значение свойства `color_ramp`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-dd60dbfe47634b"></a>

### `set_seamless(seamless: bool) → void`

[noise_texture_2d.cpp, строка 299](../source/modules/343a926e673906.html#f21)

Записывает значение свойства `seamless`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-c0dadaa9b96977"></a>

### `get_seamless() → bool`

[noise_texture_2d.cpp, строка 308](../source/modules/343a926e673906.html#f22)

Возвращает значение свойства `seamless`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-105b72d8d1ba0a"></a>

### `set_invert(invert: bool) → void`

[noise_texture_2d.cpp, строка 264](../source/modules/343a926e673906.html#f15)

Записывает значение свойства `invert`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-5f83e747d98d44"></a>

### `get_invert() → bool`

[noise_texture_2d.cpp, строка 272](../source/modules/343a926e673906.html#f16)

Возвращает значение свойства `invert`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-8e59cef98de914"></a>

### `set_in_3d_space(enable: bool) → void`

[noise_texture_2d.cpp, строка 276](../source/modules/343a926e673906.html#f17)

Записывает значение свойства `in_3d_space`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-eb66dbd1e4ea90"></a>

### `is_in_3d_space() → bool`

[noise_texture_2d.cpp, строка 283](../source/modules/343a926e673906.html#f18)

Возвращает значение свойства `in_3d_space`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-e31ce03bbbcae4"></a>

### `set_as_normal_map(as_normal_map: bool) → void`

[noise_texture_2d.cpp, строка 325](../source/modules/343a926e673906.html#f25)

Записывает значение свойства `as_normal_map`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d923e8e1b2b3d6"></a>

### `is_normal_map() → bool`

[noise_texture_2d.cpp, строка 334](../source/modules/343a926e673906.html#f26)

Возвращает значение свойства `as_normal_map`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-78c1a49f5f9ac5"></a>

### `set_normalize(normalize: bool) → void`

[noise_texture_2d.cpp, строка 366](../source/modules/343a926e673906.html#f30)

Записывает значение свойства `normalize`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-4c16cd166a7235"></a>

### `is_normalized() → bool`

[noise_texture_2d.cpp, строка 374](../source/modules/343a926e673906.html#f31)

Возвращает значение свойства `normalize`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-7e9ec13b1e2da3"></a>

### `set_seamless_blend_skirt(seamless_blend_skirt: float) → void`

[noise_texture_2d.cpp, строка 312](../source/modules/343a926e673906.html#f23)

Записывает значение свойства `seamless_blend_skirt`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-655ecfcb1ac749"></a>

### `get_seamless_blend_skirt() → float`

[noise_texture_2d.cpp, строка 321](../source/modules/343a926e673906.html#f24)

Возвращает значение свойства `seamless_blend_skirt`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-3ef0614634559a"></a>

### `set_bump_strength(bump_strength: float) → void`

[noise_texture_2d.cpp, строка 338](../source/modules/343a926e673906.html#f27)

Записывает значение свойства `bump_strength`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-6ed8a4e7fb44ae"></a>

### `get_bump_strength() → float`

[noise_texture_2d.cpp, строка 348](../source/modules/343a926e673906.html#f28)

Возвращает значение свойства `bump_strength`. Ограничения и смысл значения приведены в описании свойства выше.

## Реализация в исходниках

- [modules/noise/noise_texture_2d.cpp](../source/modules/343a926e673906.html)
- [modules/noise/noise_texture_2d.h](../source/modules/d2d34ca904b5ba.html)
