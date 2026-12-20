# NoiseTexture3D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Texture3D](type-Texture3D.md) → [Texture](type-Texture.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/noise/doc_classes/NoiseTexture3D.xml)

3D-текстура, заполненная шумом, созданным объектом [Noise](type-Noise.md).

Использует библиотеку [FastNoiseLite](type-FastNoiseLite.md) или другие генераторы шума для заполнения данных текстуры нужного вам размера.
Класс использует [Thread](type-Thread.md) для внутренней генерации данных текстуры, поэтому `Texture3D.get_data` может вернуть `null`, если процесс генерации еще не завершен. В этом случае вам нужно дождаться генерации текстуры перед доступом к изображению:


```
var texture = NoiseTexture3D.new()
texture.noise = FastNoiseLite.new()
await texture.changed
var data = texture.get_data()
```

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Свойства

<a id="entry-0fd212282a394e"></a>

### `color_ramp`

Тип `Gradient` · Запись `set_color_ramp` · Чтение `get_color_ramp`

[Gradient](type-Gradient.md), который используется для сопоставления яркости каждого пикселя со значением цвета.

<a id="entry-d550a7dbb4c59a"></a>

### `depth`

Тип `int` · Запись `set_depth` · Чтение `get_depth` · По умолчанию `64`

Глубина созданной текстуры (в пикселях).

<a id="entry-9bd173d2272e61"></a>

### `height`

Тип `int` · Запись `set_height` · Чтение `get_height` · По умолчанию `64`

Высота сгенерированной текстуры (в пикселях).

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

<a id="entry-b75a2fa275ffbf"></a>

### `seamless`

Тип `bool` · Запись `set_seamless` · Чтение `get_seamless` · По умолчанию `false`

Если `true`, бесшовная текстура запрашивается из ресурса [Noise](type-Noise.md).
**Примечание:** Бесшовные текстуры шума могут генерироваться дольше и/или могут иметь меньшую контрастность по сравнению с небесшовным шумом в зависимости от используемого ресурса [Noise](type-Noise.md). Это связано с тем, что некоторые реализации используют более высокие измерения для создания бесшовного шума.
**Примечание:** Реализация [FastNoiseLite](type-FastNoiseLite.md) по умолчанию использует резервный путь для бесшовной генерации. Если использовать `width`, `height` или `depth` ниже, чем по умолчанию, вам может потребоваться увеличить `seamless_blend_skirt`, чтобы сделать бесшовное смешивание более эффективным.

<a id="entry-96fe005d902798"></a>

### `seamless_blend_skirt`

Тип `float` · Запись `set_seamless_blend_skirt` · Чтение `get_seamless_blend_skirt` · По умолчанию `0.1`

Используется для реализации по умолчанию/резервного варианта создания бесшовной текстуры. Определяет расстояние, на котором смешиваются швы. Высокие значения могут привести к снижению детализации и контрастности. Дополнительные сведения см. в разделе [Noise](type-Noise.md).
**Примечание:** Если вы используете `width`, `height` или `depth` ниже, чем по умолчанию, вам может потребоваться увеличить `seamless_blend_skirt`, чтобы сделать бесшовное смешивание более эффективным.

<a id="entry-4b9bfb2e646fa5"></a>

### `width`

Тип `int` · Запись `set_width` · Чтение `get_width` · По умолчанию `64`

Ширина сгенерированной текстуры (в пикселях).

## Дополнительные методы в дампе Windows

<a id="entry-6bc67f80791973"></a>

### `set_width(width: int) → void`

[noise_texture_3d.cpp, строка 241](../source/modules/5b6d3296f57894.html#f13)

Записывает значение свойства `width`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-1e0e7b2f4a498f"></a>

### `set_height(height: int) → void`

[noise_texture_3d.cpp, строка 250](../source/modules/5b6d3296f57894.html#f14)

Записывает значение свойства `height`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-3395f4e7275bdc"></a>

### `set_depth(depth: int) → void`

[noise_texture_3d.cpp, строка 259](../source/modules/5b6d3296f57894.html#f15)

Записывает значение свойства `depth`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-f6e4a25af0a71d"></a>

### `set_noise(noise: Noise) → void`

[noise_texture_3d.cpp, строка 223](../source/modules/5b6d3296f57894.html#f11)

Записывает значение свойства `noise`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-600f305244acb2"></a>

### `get_noise() → Noise`

[noise_texture_3d.cpp, строка 237](../source/modules/5b6d3296f57894.html#f12)

Возвращает значение свойства `noise`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-61923e35c28423"></a>

### `set_color_ramp(gradient: Gradient) → void`

[noise_texture_3d.cpp, строка 306](../source/modules/5b6d3296f57894.html#f22)

Записывает значение свойства `color_ramp`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-ea14cafc2e8f0b"></a>

### `get_color_ramp() → Gradient`

[noise_texture_3d.cpp, строка 332](../source/modules/5b6d3296f57894.html#f25)

Возвращает значение свойства `color_ramp`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-dd60dbfe47634b"></a>

### `set_seamless(seamless: bool) → void`

[noise_texture_3d.cpp, строка 280](../source/modules/5b6d3296f57894.html#f18)

Записывает значение свойства `seamless`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-c0dadaa9b96977"></a>

### `get_seamless() → bool`

[noise_texture_3d.cpp, строка 289](../source/modules/5b6d3296f57894.html#f19)

Возвращает значение свойства `seamless`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-105b72d8d1ba0a"></a>

### `set_invert(invert: bool) → void`

[noise_texture_3d.cpp, строка 268](../source/modules/5b6d3296f57894.html#f16)

Записывает значение свойства `invert`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-5f83e747d98d44"></a>

### `get_invert() → bool`

[noise_texture_3d.cpp, строка 276](../source/modules/5b6d3296f57894.html#f17)

Возвращает значение свойства `invert`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-78c1a49f5f9ac5"></a>

### `set_normalize(normalize: bool) → void`

[noise_texture_3d.cpp, строка 320](../source/modules/5b6d3296f57894.html#f23)

Записывает значение свойства `normalize`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-4c16cd166a7235"></a>

### `is_normalized() → bool`

[noise_texture_3d.cpp, строка 328](../source/modules/5b6d3296f57894.html#f24)

Возвращает значение свойства `normalize`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-7e9ec13b1e2da3"></a>

### `set_seamless_blend_skirt(seamless_blend_skirt: float) → void`

[noise_texture_3d.cpp, строка 293](../source/modules/5b6d3296f57894.html#f20)

Записывает значение свойства `seamless_blend_skirt`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-655ecfcb1ac749"></a>

### `get_seamless_blend_skirt() → float`

[noise_texture_3d.cpp, строка 302](../source/modules/5b6d3296f57894.html#f21)

Возвращает значение свойства `seamless_blend_skirt`. Ограничения и смысл значения приведены в описании свойства выше.

## Реализация в исходниках

- [modules/noise/noise_texture_3d.cpp](../source/modules/5b6d3296f57894.html)
