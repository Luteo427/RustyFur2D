# AudioEffectDelay

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [AudioEffect](type-AudioEffect.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/AudioEffectDelay.xml)

Добавляет эффект задержки звука к аудиошине.
Имитирует эхо, воспроизводя входной звук через определенный промежуток времени.

Эффект «задержки» воспроизводит входной аудиосигнал через определенный промежуток времени. Каждое повторение называется «отрывком задержки» или просто «отрывком». Отрывки задержки могут воспроизводиться несколько раз, создавая звук повторяющегося, затухающего эха. Эффекты задержки варьируются от едва заметного эха до выраженного смешения предыдущих звуков с новыми.
См. также [AudioEffectReverb](type-AudioEffectReverb.md) для размытого, непрерывного эха.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [Audio buses](../manual/tutorials/audio/audio_buses.html)
- [Audio effects](../manual/tutorials/audio/audio_effects.html)

## Свойства

<a id="entry-e3fb2409cf6a06"></a>

### `dry`

Тип `float` · Запись `set_dry` · Чтение `get_dry` · По умолчанию `1.0`

Коэффициент громкости исходного аудио. Значение может варьироваться от 0 до 1.

<a id="entry-f7c4df9766b8f4"></a>

### `feedback_active`

Тип `bool` · Запись `set_feedback_active` · Чтение `is_feedback_active` · По умолчанию `false`

Если `true`, включена обратная связь, при которой отводы повторяются после воспроизведения.

<a id="entry-3a6b55eb238cf2"></a>

### `feedback_delay_ms`

Тип `float` · Запись `set_feedback_delay_ms` · Чтение `get_feedback_delay_ms` · По умолчанию `340.0`

Задержка обратной связи в миллисекундах. Значение может варьироваться от 0 до 1500.

<a id="entry-860b3a156dd415"></a>

### `feedback_level_db`

Тип `float` · Запись `set_feedback_level_db` · Чтение `get_feedback_level_db` · По умолчанию `-6.0`

Коэффициент усиления обратной связи, в дБ. Значение может варьироваться от -60 до 0.

<a id="entry-4733046ac2da8b"></a>

### `feedback_lowpass`

Тип `float` · Запись `set_feedback_lowpass` · Чтение `get_feedback_lowpass` · По умолчанию `16000.0`

Фильтр нижних частот для обратной связи, в Гц. Частоты выше этого значения отфильтровываются. Значение может варьироваться от 1 до 16000.

<a id="entry-74ab81c2809686"></a>

### `tap1_active`

Тип `bool` · Запись `set_tap1_active` · Чтение `is_tap1_active` · По умолчанию `true`

Если `true`, первое касание будет включено.

<a id="entry-50f956f0768d14"></a>

### `tap1_delay_ms`

Тип `float` · Запись `set_tap1_delay_ms` · Чтение `get_tap1_delay_ms` · По умолчанию `250.0`

Время задержки первого отвода в миллисекундах относительно исходного аудиосигнала. Значение может находиться в диапазоне от 0 до 1500.

<a id="entry-688483a77c0ff7"></a>

### `tap1_level_db`

Тип `float` · Запись `set_tap1_level_db` · Чтение `get_tap1_level_db` · По умолчанию `-6.0`

Усиление первого отвода, в дБ. Значение может находиться в диапазоне от -60 до 0.

<a id="entry-ca47412e4b9295"></a>

### `tap1_pan`

Тип `float` · Запись `set_tap1_pan` · Чтение `get_tap1_pan` · По умолчанию `0.2`

Позиция панорамирования первого отвода. Отрицательные значения смещают звук влево, положительные — вправо. Значение может находиться в диапазоне от -1 до 1.

<a id="entry-b204221ebec183"></a>

### `tap2_active`

Тип `bool` · Запись `set_tap2_active` · Чтение `is_tap2_active` · По умолчанию `true`

Если `true`, второе нажатие будет включено.

<a id="entry-2dfcd2dcbc404b"></a>

### `tap2_delay_ms`

Тип `float` · Запись `set_tap2_delay_ms` · Чтение `get_tap2_delay_ms` · По умолчанию `500.0`

Время задержки второго отвода в миллисекундах относительно исходного аудиосигнала. Значение может находиться в диапазоне от 0 до 1500.

<a id="entry-075833739b09d1"></a>

### `tap2_level_db`

Тип `float` · Запись `set_tap2_level_db` · Чтение `get_tap2_level_db` · По умолчанию `-12.0`

Усиление для второго отвода, в дБ. Значение может варьироваться от -60 до 0.

<a id="entry-71996f9e782975"></a>

### `tap2_pan`

Тип `float` · Запись `set_tap2_pan` · Чтение `get_tap2_pan` · По умолчанию `-0.4`

Положение панорамирования для второго отвода. Отрицательные значения панорамируют звук влево, положительные — вправо. Значение может варьироваться от -1 до 1.

## Дополнительные методы в дампе Windows

<a id="entry-c65f7518ed983e"></a>

### `set_dry(amount: float) → void`

[audio_effect_delay.cpp, строка 145](../source/servers/b21e25dc4af4c0.html#f3)

Записывает значение свойства `dry`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-6440786be0917e"></a>

### `get_dry() → float`

[audio_effect_delay.cpp, строка 149](../source/servers/b21e25dc4af4c0.html#f4)

Возвращает значение свойства `dry`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-e1025bc5d1118e"></a>

### `set_tap1_active(amount: bool) → void`

[audio_effect_delay.cpp, строка 153](../source/servers/b21e25dc4af4c0.html#f5)

Записывает значение свойства `tap1_active`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-2d534eae1885fd"></a>

### `is_tap1_active() → bool`

[audio_effect_delay.cpp, строка 157](../source/servers/b21e25dc4af4c0.html#f6)

Возвращает значение свойства `tap1_active`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-f5562e8badb429"></a>

### `set_tap1_delay_ms(amount: float) → void`

[audio_effect_delay.cpp, строка 161](../source/servers/b21e25dc4af4c0.html#f7)

Записывает значение свойства `tap1_delay_ms`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-c357d5343b9b86"></a>

### `get_tap1_delay_ms() → float`

[audio_effect_delay.cpp, строка 165](../source/servers/b21e25dc4af4c0.html#f8)

Возвращает значение свойства `tap1_delay_ms`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-0cc72ecb204f17"></a>

### `set_tap1_level_db(amount: float) → void`

[audio_effect_delay.cpp, строка 169](../source/servers/b21e25dc4af4c0.html#f9)

Записывает значение свойства `tap1_level_db`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-864a1077c74efa"></a>

### `get_tap1_level_db() → float`

[audio_effect_delay.cpp, строка 173](../source/servers/b21e25dc4af4c0.html#f10)

Возвращает значение свойства `tap1_level_db`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-c387bc1ca78ca7"></a>

### `set_tap1_pan(amount: float) → void`

[audio_effect_delay.cpp, строка 177](../source/servers/b21e25dc4af4c0.html#f11)

Записывает значение свойства `tap1_pan`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-88ac7749786346"></a>

### `get_tap1_pan() → float`

[audio_effect_delay.cpp, строка 181](../source/servers/b21e25dc4af4c0.html#f12)

Возвращает значение свойства `tap1_pan`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-614690377da1b6"></a>

### `set_tap2_active(amount: bool) → void`

[audio_effect_delay.cpp, строка 185](../source/servers/b21e25dc4af4c0.html#f13)

Записывает значение свойства `tap2_active`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-3b1d869eb1205a"></a>

### `is_tap2_active() → bool`

[audio_effect_delay.cpp, строка 189](../source/servers/b21e25dc4af4c0.html#f14)

Возвращает значение свойства `tap2_active`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-ad53be4f2fbc6e"></a>

### `set_tap2_delay_ms(amount: float) → void`

[audio_effect_delay.cpp, строка 193](../source/servers/b21e25dc4af4c0.html#f15)

Записывает значение свойства `tap2_delay_ms`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b96a5eaa2b6579"></a>

### `get_tap2_delay_ms() → float`

[audio_effect_delay.cpp, строка 197](../source/servers/b21e25dc4af4c0.html#f16)

Возвращает значение свойства `tap2_delay_ms`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-3fa3ea1240dd25"></a>

### `set_tap2_level_db(amount: float) → void`

[audio_effect_delay.cpp, строка 201](../source/servers/b21e25dc4af4c0.html#f17)

Записывает значение свойства `tap2_level_db`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-93c9aa72cce6d3"></a>

### `get_tap2_level_db() → float`

[audio_effect_delay.cpp, строка 205](../source/servers/b21e25dc4af4c0.html#f18)

Возвращает значение свойства `tap2_level_db`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-fba377b0212ddf"></a>

### `set_tap2_pan(amount: float) → void`

[audio_effect_delay.cpp, строка 209](../source/servers/b21e25dc4af4c0.html#f19)

Записывает значение свойства `tap2_pan`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-4c27f8015dc973"></a>

### `get_tap2_pan() → float`

[audio_effect_delay.cpp, строка 213](../source/servers/b21e25dc4af4c0.html#f20)

Возвращает значение свойства `tap2_pan`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-d3b9239d8e9be9"></a>

### `set_feedback_active(amount: bool) → void`

[audio_effect_delay.cpp, строка 217](../source/servers/b21e25dc4af4c0.html#f21)

Записывает значение свойства `feedback_active`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-706eda31d05f16"></a>

### `is_feedback_active() → bool`

[audio_effect_delay.cpp, строка 221](../source/servers/b21e25dc4af4c0.html#f22)

Возвращает значение свойства `feedback_active`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-5cc1d6567074d3"></a>

### `set_feedback_delay_ms(amount: float) → void`

[audio_effect_delay.cpp, строка 225](../source/servers/b21e25dc4af4c0.html#f23)

Записывает значение свойства `feedback_delay_ms`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-7a4276c32eb3d3"></a>

### `get_feedback_delay_ms() → float`

[audio_effect_delay.cpp, строка 229](../source/servers/b21e25dc4af4c0.html#f24)

Возвращает значение свойства `feedback_delay_ms`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-bdd91945f1b9c2"></a>

### `set_feedback_level_db(amount: float) → void`

[audio_effect_delay.cpp, строка 233](../source/servers/b21e25dc4af4c0.html#f25)

Записывает значение свойства `feedback_level_db`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-0c6072f90baa59"></a>

### `get_feedback_level_db() → float`

[audio_effect_delay.cpp, строка 237](../source/servers/b21e25dc4af4c0.html#f26)

Возвращает значение свойства `feedback_level_db`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-55f5f11f05b675"></a>

### `set_feedback_lowpass(amount: float) → void`

[audio_effect_delay.cpp, строка 241](../source/servers/b21e25dc4af4c0.html#f27)

Записывает значение свойства `feedback_lowpass`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-ac906540e7ef49"></a>

### `get_feedback_lowpass() → float`

[audio_effect_delay.cpp, строка 245](../source/servers/b21e25dc4af4c0.html#f28)

Возвращает значение свойства `feedback_lowpass`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [servers/audio/effects/audio_effect_delay.cpp](../source/servers/b21e25dc4af4c0.html)
- [servers/audio/effects/audio_effect_delay.h](../source/servers/1eceb50a14ddef.html)
