# AudioStreamGenerator

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [AudioStream](type-AudioStream.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/AudioStreamGenerator.xml)

Аудиопоток с утилитами для процедурной генерации звука.

[AudioStreamGenerator](type-AudioStreamGenerator.md) — это тип аудиопотока, который не воспроизводит звуки сам по себе; вместо этого он ожидает, что скрипт сгенерирует для него аудиоданные. См. также [AudioStreamGeneratorPlayback](type-AudioStreamGeneratorPlayback.md).
Вот пример того, как использовать его для генерации синусоидальной волны:



```gdscript
var playback # Будет содержать AudioStreamGeneratorPlayback.
@onready var sample_hz = $AudioStreamPlayer.stream.mix_rate
var pulse_hz = 440.0 # Частота звуковой волны.
var phase = 0.0

func _ready():
	$AudioStreamPlayer.play()
	playback = $AudioStreamPlayer.get_stream_playback()
	fill_buffer()

func fill_buffer():
	var increment = pulse_hz / sample_hz
	var frames_available = playback.get_frames_available()

	for i in range(frames_available):
		playback.push_frame(Vector2.ONE * sin(phase * TAU))
		phase = fmod(phase + increment, 1.0)
```




```csharp
[Export] public AudioStreamPlayer Player { get; set; }

private AudioStreamGeneratorPlayback _playback; // Будет содержать AudioStreamGeneratorPlayback.
private float _sampleHz;
private float _pulseHz = 440.0f; // Частота звуковой волны.
private double phase = 0.0;

public override void _Ready()
{
	if (Player.Stream is AudioStreamGenerator generator) // Введите в качестве генератора для доступа к MixRate.
	{
		_sampleHz = generator.MixRate;
		Player.Play();
		_playback = (AudioStreamGeneratorPlayback)Player.GetStreamPlayback();
		FillBuffer();
	}
}

public void FillBuffer()
{
	float increment = _pulseHz / _sampleHz;
	int framesAvailable = _playback.GetFramesAvailable();

	for (int i = 0; i < framesAvailable; i++)
	{
		_playback.PushFrame(Vector2.One * (float)Mathf.Sin(phase * Mathf.Tau));
		phase = Mathf.PosMod(phase + increment, 1.0);
	}
}
```



В приведенном выше примере узел "AudioStreamPlayer" должен использовать [AudioStreamGenerator](type-AudioStreamGenerator.md) в качестве своего потока. Функция `fill_buffer` предоставляет аудиоданные для аппроксимации синусоидальной волны.
См. также [AudioEffectSpectrumAnalyzer](type-AudioEffectSpectrumAnalyzer.md) для выполнения анализа аудиоспектра в реальном времени.
**Примечание:** Из-за ограничений производительности этот класс лучше всего использовать из C# или из скомпилированного языка через GDExtension. Если вы все еще хотите использовать этот класс из GDScript, рассмотрите возможность использования более низкого `mix_rate`, например 11 025 Гц или 22 050 Гц.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [Audio streams](../manual/tutorials/audio/audio_streams.html)
- [Audio Generator Demo](https://godotengine.org/asset-library/asset/2759)

## Свойства

<a id="entry-fef673ce7ce7d8"></a>

### `buffer_length`

Тип `float` · Запись `set_buffer_length` · Чтение `get_buffer_length` · По умолчанию `0.5`

Длина буфера для генерации (в секундах). Более низкие значения приводят к меньшей задержке, но требуют, чтобы скрипт генерировал аудиоданные быстрее, что приводит к увеличению использования ЦП и большему риску взлома звука, если ЦП не справляется.

<a id="entry-116517456a8e57"></a>

### `mix_rate`

Тип `float` · Запись `set_mix_rate` · Чтение `get_mix_rate` · По умолчанию `44100.0`

Частота дискретизации для использования (в Гц). Более высокие значения более требовательны к ЦП для генерации, но приводят к лучшему качеству.
В играх обычно используются частоты дискретизации `11025`, `16000`, `22050`, `32000`, `44100` и `48000`.
Согласно [теореме дискретизации Найквиста-Шеннона](https://en.wikipedia.org/wiki/Nyquist%E2%80%93Shannon_sampling_theorem), для человеческого слуха нет никакой разницы в качестве при выходе за пределы 40 000 Гц (поскольку большинство людей могут слышать только до ~20 000 Гц, часто меньше). Если вы генерируете более низкие звуки, такие как голоса, можно использовать более низкие частоты дискретизации, такие как `32000` или `22050` без потери качества.
**Примечание:** [AudioStreamGenerator](type-AudioStreamGenerator.md) не выполняет автоматическую передискретизацию (resampling) входных данных, для получения ожидаемого результата `mix_rate_mode` должен соответствовать частоте дискретизации входных данных.
**Примечание:** Если вы используете [AudioEffectCapture](type-AudioEffectCapture.md) в качестве источника данных, установите `mix_rate_mode` на `MIX_RATE_INPUT` или `MIX_RATE_OUTPUT`, чтобы автоматически соответствовать текущей частоте микширования [AudioServer](type-AudioServer.md).

<a id="entry-9f4af76f780bf4"></a>

### `mix_rate_mode`

Тип `int` · Запись `set_mix_rate_mode` · Чтение `get_mix_rate_mode` · Перечисление `AudioStreamGenerator.AudioStreamGeneratorMixRate` · По умолчанию `2`

Режим скорости смешивания. Если установлено значение `MIX_RATE_CUSTOM`, используется `mix_rate`, в противном случае используется текущая скорость смешивания [AudioServer](type-AudioServer.md).

## Константы и перечисления

<a id="entry-8475c581a77817"></a>

### `MIX_RATE_OUTPUT`

Значение `0` · Перечисление `AudioStreamGeneratorMixRate`

Текущая скорость микширования выходного сигнала [AudioServer](type-AudioServer.md).

<a id="entry-f51322643281d6"></a>

### `MIX_RATE_INPUT`

Значение `1` · Перечисление `AudioStreamGeneratorMixRate`

Текущая скорость микширования входного сигнала [AudioServer](type-AudioServer.md).

<a id="entry-ee21b064fad64f"></a>

### `MIX_RATE_CUSTOM`

Значение `2` · Перечисление `AudioStreamGeneratorMixRate`

Пользовательская скорость смешивания, указанная `mix_rate`.

<a id="entry-a22a767cef86d5"></a>

### `MIX_RATE_MAX`

Значение `3` · Перечисление `AudioStreamGeneratorMixRate`

Максимальное значение для перечисления режима скорости смешивания.

## Дополнительные методы в дампе Windows

<a id="entry-89b02c263855d8"></a>

### `set_mix_rate(hz: float) → void`

[audio_stream_generator.cpp, строка 35](../source/servers/9abdcfffab3b13.html#f0)

Записывает значение свойства `mix_rate`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d4ca716124953d"></a>

### `get_mix_rate() → float`

[audio_stream_generator.cpp, строка 39](../source/servers/9abdcfffab3b13.html#f1)

Возвращает значение свойства `mix_rate`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-1fe2483f4eed40"></a>

### `set_mix_rate_mode(mode: enum::AudioStreamGenerator.AudioStreamGeneratorMixRate) → void`

[audio_stream_generator.cpp, строка 43](../source/servers/9abdcfffab3b13.html#f2)

Записывает значение свойства `mix_rate_mode`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-73aa127aebba5d"></a>

### `get_mix_rate_mode() → enum::AudioStreamGenerator.AudioStreamGeneratorMixRate`

[audio_stream_generator.cpp, строка 48](../source/servers/9abdcfffab3b13.html#f3)

Возвращает значение свойства `mix_rate_mode`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-c4d44d771657e9"></a>

### `set_buffer_length(seconds: float) → void`

[audio_stream_generator.cpp, строка 52](../source/servers/9abdcfffab3b13.html#f4)

Записывает значение свойства `buffer_length`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-98458dd3ae0ea9"></a>

### `get_buffer_length() → float`

[audio_stream_generator.cpp, строка 56](../source/servers/9abdcfffab3b13.html#f5)

Возвращает значение свойства `buffer_length`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [servers/audio/effects/audio_stream_generator.cpp](../source/servers/9abdcfffab3b13.html)
- [servers/audio/effects/audio_stream_generator.h](../source/servers/a235e77c5ec198.html)
