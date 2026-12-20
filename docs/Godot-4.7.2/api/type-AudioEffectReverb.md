# AudioEffectReverb

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [AudioEffect](type-AudioEffect.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/AudioEffectReverb.xml)

Добавляет эффект реверберации к аудиошине.
Имитирует эхо, воспроизводя размытую версию входного аудиосигнала.

Эффект «реверберации» воспроизводит входной аудиосигнал непрерывно, затухая в течение определенного периода времени. Он имитирует звуки в различных типах помещений, от небольших комнат до больших пещер.
См. также [AudioEffectDelay](type-AudioEffectDelay.md) для неразмытого типа эха.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [Audio buses](../manual/tutorials/audio/audio_buses.html)
- [Audio effects](../manual/tutorials/audio/audio_effects.html)
- [Third Person Shooter (TPS) Demo](https://godotengine.org/asset-library/asset/2710)

## Свойства

<a id="entry-a582966b2a2766"></a>

### `damping`

Тип `float` · Запись `set_damping` · Чтение `get_damping` · По умолчанию `0.5`

Определяет степень отражательной способности стен воображаемой комнаты. Чем выше отражательная способность, тем больше высокочастотного содержимого в реверберации. Значение может варьироваться от 0 до 1.

<a id="entry-e3fb2409cf6a06"></a>

### `dry`

Тип `float` · Запись `set_dry` · Чтение `get_dry` · По умолчанию `1.0`

Коэффициент громкости исходного аудио. При значении 0 воспроизводится только измененный аудиофайл. Значение может варьироваться от 0 до 1.

<a id="entry-da10af2e2405a6"></a>

### `hipass`

Тип `float` · Запись `set_hpf` · Чтение `get_hpf` · По умолчанию `0.0`

Фильтр верхних частот пропускает частоты выше определенного порогового значения и ослабляет частоты ниже этого порога. Значение может варьироваться от 0 до 1.

<a id="entry-08b4335122ae5b"></a>

### `predelay_feedback`

Тип `float` · Запись `set_predelay_feedback` · Чтение `get_predelay_feedback` · По умолчанию `0.4`

Коэффициент усиления ранних отражений. При более высоких значениях ранние отражения звучат громче и длятся дольше. Значение может варьироваться от 0 до 1.

<a id="entry-1c346a7a7d0fb5"></a>

### `predelay_msec`

Тип `float` · Запись `set_predelay_msec` · Чтение `get_predelay_msec` · По умолчанию `150.0`

Время между исходным аудиосигналом и первыми отражениями сигнала реверберации, в миллисекундах. Значение может варьироваться от 20 до 500.

<a id="entry-9f217087c73635"></a>

### `room_size`

Тип `float` · Запись `set_room_size` · Чтение `get_room_size` · По умолчанию `0.8`

Размеры имитируемой комнаты. Больше — больше эхо. Значение может быть от 0 до 1.

<a id="entry-edbda2a7cec231"></a>

### `spread`

Тип `float` · Запись `set_spread` · Чтение `get_spread` · По умолчанию `1.0`

Расширяет или сужает стереоизображение хвоста реверберации. При значении 1 расширение происходит полностью. Значение может варьироваться от 0 до 1.

<a id="entry-8504a95c9499a6"></a>

### `wet`

Тип `float` · Запись `set_wet` · Чтение `get_wet` · По умолчанию `0.5`

Коэффициент громкости модифицированного аудио. При значении 0 воспроизводится только исходный аудиофайл. Значение может варьироваться от 0 до 1.

## Дополнительные методы в дампе Windows

<a id="entry-5eff73a13b997b"></a>

### `set_predelay_msec(msec: float) → void`

[audio_effect_reverb.cpp, строка 92](../source/servers/d168567eadc6c8.html#f3)

Записывает значение свойства `predelay_msec`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-14e2d25f6e30c7"></a>

### `get_predelay_msec() → float`

[audio_effect_reverb.cpp, строка 124](../source/servers/d168567eadc6c8.html#f11)

Возвращает значение свойства `predelay_msec`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-9ef4999c169890"></a>

### `set_predelay_feedback(feedback: float) → void`

[audio_effect_reverb.cpp, строка 96](../source/servers/d168567eadc6c8.html#f4)

Записывает значение свойства `predelay_feedback`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-c8661bd0a1c084"></a>

### `get_predelay_feedback() → float`

[audio_effect_reverb.cpp, строка 128](../source/servers/d168567eadc6c8.html#f12)

Возвращает значение свойства `predelay_feedback`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-bf588dc106e3fe"></a>

### `set_room_size(size: float) → void`

[audio_effect_reverb.cpp, строка 100](../source/servers/d168567eadc6c8.html#f5)

Записывает значение свойства `room_size`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b14f121f68fd5a"></a>

### `get_room_size() → float`

[audio_effect_reverb.cpp, строка 132](../source/servers/d168567eadc6c8.html#f13)

Возвращает значение свойства `room_size`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-96d76d9e82e545"></a>

### `set_damping(amount: float) → void`

[audio_effect_reverb.cpp, строка 104](../source/servers/d168567eadc6c8.html#f6)

Записывает значение свойства `damping`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-42541ecf31497f"></a>

### `get_damping() → float`

[audio_effect_reverb.cpp, строка 136](../source/servers/d168567eadc6c8.html#f14)

Возвращает значение свойства `damping`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-8fa48123d61736"></a>

### `set_spread(amount: float) → void`

[audio_effect_reverb.cpp, строка 108](../source/servers/d168567eadc6c8.html#f7)

Записывает значение свойства `spread`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-3c62e6489a7a1e"></a>

### `get_spread() → float`

[audio_effect_reverb.cpp, строка 140](../source/servers/d168567eadc6c8.html#f15)

Возвращает значение свойства `spread`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-c65f7518ed983e"></a>

### `set_dry(amount: float) → void`

[audio_effect_reverb.cpp, строка 112](../source/servers/d168567eadc6c8.html#f8)

Записывает значение свойства `dry`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-6440786be0917e"></a>

### `get_dry() → float`

[audio_effect_reverb.cpp, строка 144](../source/servers/d168567eadc6c8.html#f16)

Возвращает значение свойства `dry`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-4c9d1b5e7cc16d"></a>

### `set_wet(amount: float) → void`

[audio_effect_reverb.cpp, строка 116](../source/servers/d168567eadc6c8.html#f9)

Записывает значение свойства `wet`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-94a55a60cd9a4c"></a>

### `get_wet() → float`

[audio_effect_reverb.cpp, строка 148](../source/servers/d168567eadc6c8.html#f17)

Возвращает значение свойства `wet`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-75881ec0b802ba"></a>

### `set_hpf(amount: float) → void`

[audio_effect_reverb.cpp, строка 120](../source/servers/d168567eadc6c8.html#f10)

Записывает значение свойства `hipass`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-6fd23f14e02e04"></a>

### `get_hpf() → float`

[audio_effect_reverb.cpp, строка 152](../source/servers/d168567eadc6c8.html#f18)

Возвращает значение свойства `hipass`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [servers/audio/effects/audio_effect_reverb.cpp](../source/servers/d168567eadc6c8.html)
