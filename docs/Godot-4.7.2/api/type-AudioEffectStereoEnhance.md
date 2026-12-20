# AudioEffectStereoEnhance

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [AudioEffect](type-AudioEffect.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/AudioEffectStereoEnhance.xml)

Добавляет эффект стереоманипуляции к аудиошине.
Управляет усилением боковых каналов и расширяет стереоизображение.

Регулирует усиление левого и правого каналов и преобразует моно звук в стерео за счет сдвига фазы.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [Audio buses](../manual/tutorials/audio/audio_buses.html)
- [Audio effects](../manual/tutorials/audio/audio_effects.html)

## Свойства

<a id="entry-6945d698c90c42"></a>

### `pan_pullout`

Тип `float` · Запись `set_pan_pullout` · Чтение `get_pan_pullout` · По умолчанию `1.0`

Усиление боковых каналов, если они есть. Значение 0 приведет к преобразованию стереосигнала в моно. Значение может варьироваться от 0 до 4.

<a id="entry-5386214cf711f0"></a>

### `surround`

Тип `float` · Запись `set_surround` · Чтение `get_surround` · По умолчанию `0.0`

Расширяет стереоизображение за счет сдвига фазы в сочетании с параметром `time_pullout_ms`. Просто перемещает звук в левый канал, если `time_pullout_ms` равен 0. Значение может варьироваться от 0 до 1.

<a id="entry-a00cdfb65a2b66"></a>

### `time_pullout_ms`

Тип `float` · Запись `set_time_pullout` · Чтение `get_time_pullout` · По умолчанию `0.0`

Расширяет стереоизображение за счет сдвига фазы в сочетании с `surround`. Задерживает правый канал, если `surround` равно 0. Значение указывается в миллисекундах и может варьироваться от 0 до 50.

## Дополнительные методы в дампе Windows

<a id="entry-cc23edf09660d5"></a>

### `set_pan_pullout(amount: float) → void`

[audio_effect_stereo_enhance.cpp, строка 107](../source/servers/27270486090440.html#f3)

Записывает значение свойства `pan_pullout`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-eeb28a49349d14"></a>

### `get_pan_pullout() → float`

[audio_effect_stereo_enhance.cpp, строка 111](../source/servers/27270486090440.html#f4)

Возвращает значение свойства `pan_pullout`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-82d78788aa4af9"></a>

### `set_time_pullout(amount: float) → void`

[audio_effect_stereo_enhance.cpp, строка 115](../source/servers/27270486090440.html#f5)

Записывает значение свойства `time_pullout_ms`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-c6d8f19a00d05f"></a>

### `get_time_pullout() → float`

[audio_effect_stereo_enhance.cpp, строка 119](../source/servers/27270486090440.html#f6)

Возвращает значение свойства `time_pullout_ms`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-ccabe6445f961d"></a>

### `set_surround(amount: float) → void`

[audio_effect_stereo_enhance.cpp, строка 123](../source/servers/27270486090440.html#f7)

Записывает значение свойства `surround`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-c91b3801104dc8"></a>

### `get_surround() → float`

[audio_effect_stereo_enhance.cpp, строка 127](../source/servers/27270486090440.html#f8)

Возвращает значение свойства `surround`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [servers/audio/effects/audio_effect_stereo_enhance.cpp](../source/servers/27270486090440.html)
