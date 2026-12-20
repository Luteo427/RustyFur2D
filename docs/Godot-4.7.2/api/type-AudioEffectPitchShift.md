# AudioEffectPitchShift

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [AudioEffect](type-AudioEffect.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/AudioEffectPitchShift.xml)

Добавляет эффект изменения высоты тона к аудиошине.
Повышает или понижает высоту тона входного аудиосигнала.

Позволяет модулировать высоту тона без изменения скорости. Все частоты можно повышать или понижать с минимальным влиянием на переходные процессы.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [Audio buses](../manual/tutorials/audio/audio_buses.html)
- [Audio effects](../manual/tutorials/audio/audio_effects.html)

## Свойства

<a id="entry-c7bbc88cf0fa0e"></a>

### `fft_size`

Тип `int` · Запись `set_fft_size` · Чтение `get_fft_size` · Перечисление `AudioEffectPitchShift.FFTSize` · По умолчанию `3`

Размер буфера [быстрого преобразования Фурье](https://en.wikipedia.org/wiki/Fast_Fourier_transform). Более высокие значения сглаживают эффект во времени, но имеют большую задержку. Влияние этой большей задержки особенно заметно на аудиосигналах с резкими изменениями амплитуды.

<a id="entry-1ffc54de9713fd"></a>

### `oversampling`

Тип `int` · Запись `set_oversampling` · Чтение `get_oversampling` · По умолчанию `4`

Коэффициент передискретизации (oversampling), который следует использовать. Более высокие значения обеспечивают лучшее качество, но более требовательны к ЦП и могут вызвать потрескивание звука, если ЦП не справляется.

<a id="entry-adb4c7aad880bc"></a>

### `pitch_scale`

Тип `float` · Запись `set_pitch_scale` · Чтение `get_pitch_scale` · По умолчанию `1.0`

Шкала высоты тона для использования. `1.0` — это высота тона по умолчанию, при которой звуки воспроизводятся без изменений. `pitch_scale` может принимать значения от 0 (бесконечно низкая высота тона, неслышимая) до 16 (в 16 раз выше исходной высоты тона).

## Константы и перечисления

<a id="entry-ebc6c88b1817c1"></a>

### `FFT_SIZE_256`

Значение `0` · Перечисление `FFTSize`

Используйте буфер из 256 выборок для быстрого преобразования Фурье. Самая низкая задержка, но наименее стабильная во времени.

<a id="entry-9db11b3bed21fc"></a>

### `FFT_SIZE_512`

Значение `1` · Перечисление `FFTSize`

Используйте буфер из 512 выборок для быстрого преобразования Фурье. Низкая задержка, но менее стабильная с течением времени.

<a id="entry-04906396b3c134"></a>

### `FFT_SIZE_1024`

Значение `2` · Перечисление `FFTSize`

Используйте буфер из 1024 выборок для быстрого преобразования Фурье. Это компромисс между задержкой и стабильностью во времени.

<a id="entry-dc3a076f320b98"></a>

### `FFT_SIZE_2048`

Значение `3` · Перечисление `FFTSize`

Используйте буфер из 2048 выборок для быстрого преобразования Фурье. Высокая задержка, но стабильная во времени.

<a id="entry-4b60c443ac1925"></a>

### `FFT_SIZE_4096`

Значение `4` · Перечисление `FFTSize`

Используйте буфер из 4096 выборок для быстрого преобразования Фурье. Самая высокая задержка, но самая стабильная во времени.

<a id="entry-0fcf5c8cbe4a48"></a>

### `FFT_SIZE_MAX`

Значение `5` · Перечисление `FFTSize`

Представляет размер перечисления `FFTSize`.

## Дополнительные методы в дампе Windows

<a id="entry-c39c9008d82902"></a>

### `set_pitch_scale(rate: float) → void`

[audio_effect_pitch_shift.cpp, строка 325](../source/servers/762677953e91ba.html#f4)

Записывает значение свойства `pitch_scale`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-445fee1a4294e6"></a>

### `get_pitch_scale() → float`

[audio_effect_pitch_shift.cpp, строка 330](../source/servers/762677953e91ba.html#f5)

Возвращает значение свойства `pitch_scale`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-8d5f2d68508898"></a>

### `set_oversampling(amount: int) → void`

[audio_effect_pitch_shift.cpp, строка 334](../source/servers/762677953e91ba.html#f6)

Записывает значение свойства `oversampling`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d4e19e5e0ba0e6"></a>

### `get_oversampling() → int`

[audio_effect_pitch_shift.cpp, строка 339](../source/servers/762677953e91ba.html#f7)

Возвращает значение свойства `oversampling`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-ed76ddd9ecab3e"></a>

### `set_fft_size(size: enum::AudioEffectPitchShift.FFTSize) → void`

[audio_effect_pitch_shift.cpp, строка 343](../source/servers/762677953e91ba.html#f8)

Записывает значение свойства `fft_size`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-84958ee656e363"></a>

### `get_fft_size() → enum::AudioEffectPitchShift.FFTSize`

[audio_effect_pitch_shift.cpp, строка 348](../source/servers/762677953e91ba.html#f9)

Возвращает значение свойства `fft_size`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [servers/audio/effects/audio_effect_pitch_shift.cpp](../source/servers/762677953e91ba.html)
