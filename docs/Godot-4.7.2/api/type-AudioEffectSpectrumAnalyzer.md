# AudioEffectSpectrumAnalyzer

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [AudioEffect](type-AudioEffect.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/AudioEffectSpectrumAnalyzer.xml)

Создает [AudioEffectInstance](type-AudioEffectInstance.md), который выполняет частотный анализ и предоставляет результаты для доступа в режиме реального времени.

Вычисляет преобразование Фурье аудиосигнала. Этот эффект не изменяет звук. Может использоваться для создания визуализаций звука в реальном времени, например, спектрограммы.
Этот ресурс настраивает [AudioEffectSpectrumAnalyzerInstance](type-AudioEffectSpectrumAnalyzerInstance.md), который выполняет фактический анализ во время выполнения. Для использования этого эффекта необходимо получить экземпляр с помощью `AudioServer.get_bus_effect_instance`.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [Audio buses](../manual/tutorials/audio/audio_buses.html)
- [Audio effects](../manual/tutorials/audio/audio_effects.html)
- [Audio Spectrum Visualizer Demo](https://godotengine.org/asset-library/asset/2762)

## Свойства

<a id="entry-fef673ce7ce7d8"></a>

### `buffer_length`

Тип `float` · Запись `set_buffer_length` · Чтение `get_buffer_length` · По умолчанию `2.0`

Длительность буфера, в секундах. Большие значения позволяют хранить данные дольше, но требуют больше памяти. Значение может варьироваться от 0,1 до 4.

<a id="entry-c7bbc88cf0fa0e"></a>

### `fft_size`

Тип `int` · Запись `set_fft_size` · Чтение `get_fft_size` · Перечисление `AudioEffectSpectrumAnalyzer.FFTSize` · По умолчанию `2`

Размер буфера [Быстрого преобразования Фурье (Fast Fourier transform)](https://en.wikipedia.org/wiki/Fast_Fourier_transform). Более высокие значения сглаживают спектральный анализ с течением времени, но имеют большую задержку. Эффект этой большей задержки особенно заметен при резких изменениях амплитуды.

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

<a id="entry-c4d44d771657e9"></a>

### `set_buffer_length(seconds: float) → void`

[audio_effect_spectrum_analyzer.cpp, строка 213](../source/servers/fc898f09b8d547.html#f5)

Записывает значение свойства `buffer_length`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-98458dd3ae0ea9"></a>

### `get_buffer_length() → float`

[audio_effect_spectrum_analyzer.cpp, строка 217](../source/servers/fc898f09b8d547.html#f6)

Возвращает значение свойства `buffer_length`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-9458c0164e061d"></a>

### `set_fft_size(size: enum::AudioEffectSpectrumAnalyzer.FFTSize) → void`

[audio_effect_spectrum_analyzer.cpp, строка 221](../source/servers/fc898f09b8d547.html#f7)

Записывает значение свойства `fft_size`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-ca4040d8815798"></a>

### `get_fft_size() → enum::AudioEffectSpectrumAnalyzer.FFTSize`

[audio_effect_spectrum_analyzer.cpp, строка 226](../source/servers/fc898f09b8d547.html#f8)

Возвращает значение свойства `fft_size`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [servers/audio/effects/audio_effect_spectrum_analyzer.compat.inc](../source/servers/6f68884fe23d12.html)
- [servers/audio/effects/audio_effect_spectrum_analyzer.cpp](../source/servers/fc898f09b8d547.html)
