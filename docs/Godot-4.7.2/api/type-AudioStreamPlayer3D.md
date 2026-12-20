# AudioStreamPlayer3D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Node3D](type-Node3D.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/AudioStreamPlayer3D.xml)

Воспроизводит позиционный звук в трехмерном пространстве.

Воспроизводит аудио с позиционными звуковыми эффектами, основанными на относительном положении слушателя аудио. Позиционные эффекты включают затухание на расстоянии, направленность и эффект Доплера. Для большей реалистичности к удаленным звукам применяется фильтр нижних частот. Это можно отключить, установив `attenuation_filter_cutoff_hz` на `20500`.
По умолчанию звук слышен из положения камеры. Это можно изменить, добавив узел [AudioListener3D](type-AudioListener3D.md) в сцену и включив его, вызвав `AudioListener3D.make_current` для него.
См. также [AudioStreamPlayer](type-AudioStreamPlayer.md), чтобы воспроизвести звук непозиционно.
**Примечание:** Скрытие узла [AudioStreamPlayer3D](type-AudioStreamPlayer3D.md) не отключает его аудиовыход. Чтобы временно отключить аудиовыход [AudioStreamPlayer3D](type-AudioStreamPlayer3D.md), установите для `volume_db` очень низкое значение, например `-100` (которое не слышно человеческому уху).

core · Создание экземпляра через ClassDB доступно

## Руководства

- [Audio streams](../manual/tutorials/audio/audio_streams.html)

## Методы

<a id="entry-abdde94b6d6c8a"></a>

### `get_playback_position() → float`

[audio_stream_player_3d.cpp, строка 683](../source/scene/c814a5c599e8d1.html#f30)

Возвращает позицию в [AudioStream](type-AudioStream.md).

<a id="entry-58174d73dd7043"></a>

### `get_stream_playback() → AudioStreamPlayback`

[audio_stream_player_3d.cpp, строка 819](../source/scene/c814a5c599e8d1.html#f58)

Возвращает объект [AudioStreamPlayback](type-AudioStreamPlayback.md), связанный с этим [AudioStreamPlayer3D](type-AudioStreamPlayer3D.md).

<a id="entry-9b79433daca806"></a>

### `has_stream_playback() → bool`

[audio_stream_player_3d.cpp, строка 815](../source/scene/c814a5c599e8d1.html#f57)

Возвращает, может ли [AudioStreamPlayer](type-AudioStreamPlayer.md) вернуть объект [AudioStreamPlayback](type-AudioStreamPlayback.md) или нет.

<a id="entry-b38bc500d77aac"></a>

### `play(from_position: float = 0.0) → void`

[audio_stream_player_3d.cpp, строка 649](../source/scene/c814a5c599e8d1.html#f26)

Ставит звук в очередь для воспроизведения в следующем физическом кадре, начиная с указанной позиции `from_position` в секундах.

<a id="entry-473694249159b5"></a>

### `seek(to_position: float) → void`

[audio_stream_player_3d.cpp, строка 667](../source/scene/c814a5c599e8d1.html#f27)

Устанавливает позицию, с которой будет воспроизводиться звук, в секундах.

<a id="entry-9e81009e2a0a63"></a>

### `stop() → void`

[audio_stream_player_3d.cpp, строка 671](../source/scene/c814a5c599e8d1.html#f28)

Остановка звука.

## Свойства

<a id="entry-8420c07d5311dc"></a>

### `area_mask`

Тип `int` · Запись `set_area_mask` · Чтение `get_area_mask` · По умолчанию `0`

Определяет, какие слои [Area3D](type-Area3D.md) влияют на звук для эффектов реверберации и аудиошины. Области можно использовать для перенаправления [AudioStream](type-AudioStream.md)s так, чтобы они воспроизводились на определенной аудиошине. Примером того, как это можно использовать, является создание области «воды», чтобы звуки, воспроизводимые в воде, перенаправлялись через аудиошину, чтобы они звучали так, как будто они воспроизводятся под водой.

<a id="entry-42f589e39afc7d"></a>

### `attenuation_filter_cutoff_hz`

Тип `float` · Запись `set_attenuation_filter_cutoff_hz` · Чтение `get_attenuation_filter_cutoff_hz` · По умолчанию `5000.0`

Частота среза фильтра нижних частот ослабления в Гц. Звук выше этой частоты ослабляется сильнее, чем звук ниже этой частоты. Чтобы отключить этот эффект, установите его на `20500`, так как эта частота выше предела человеческого слуха.

<a id="entry-2e9c33a77b6f7c"></a>

### `attenuation_filter_db`

Тип `float` · Запись `set_attenuation_filter_db` · Чтение `get_attenuation_filter_db` · По умолчанию `-24.0`

Величина, в которой фильтр влияет на громкость, в децибелах.

<a id="entry-dd7616d9193b43"></a>

### `attenuation_model`

Тип `int` · Запись `set_attenuation_model` · Чтение `get_attenuation_model` · Перечисление `AudioStreamPlayer3D.AttenuationModel` · По умолчанию `0`

Решает, должен ли звук становиться тише с расстоянием линейно, квадратично, логарифмически или не зависеть от расстояния, эффективно отключая затухание.

<a id="entry-252d85d2e17d38"></a>

### `autoplay`

Тип `bool` · Запись `set_autoplay` · Чтение `is_autoplay_enabled` · По умолчанию `false`

Если `true`, звук воспроизводится при добавлении узла AudioStreamPlayer3D в дерево сцены.

<a id="entry-c14e00b36e7c4d"></a>

### `bus`

Тип `StringName` · Запись `set_bus` · Чтение `get_bus` · По умолчанию `&"Master"`

Шина, на которой воспроизводится этот звук.
**Примечание:** При установке этого свойства имейте в виду, что проверка соответствия данного имени существующей шине не выполняется. Это связано с тем, что макеты аудиошин могут быть загружены после установки этого свойства. Если данное имя не может быть разрешено во время выполнения, оно вернется к `"Master"`.

<a id="entry-2a7f773a212121"></a>

### `doppler_tracking`

Тип `int` · Запись `set_doppler_tracking` · Чтение `get_doppler_tracking` · Перечисление `AudioStreamPlayer3D.DopplerTracking` · По умолчанию `0`

Решает, на каком этапе следует рассчитывать эффект Доплера.
**Примечание:** Если `doppler_tracking` не является `DOPPLER_TRACKING_DISABLED`, но в текущем [Camera3D](type-Camera3D.md)/[AudioListener3D](type-AudioListener3D.md) отключён доплеровский трекинг, эффект Доплера будет слышен, но не будет учитывать движение текущего слушателя. Для получения точного доплеровского трекинга доплеровский трекинг следует включить как в [AudioStreamPlayer3D](type-AudioStreamPlayer3D.md), так и в текущем [Camera3D](type-Camera3D.md)/[AudioListener3D](type-AudioListener3D.md).

<a id="entry-3cd7651c7fb8b7"></a>

### `emission_angle_degrees`

Тип `float` · Запись `set_emission_angle` · Чтение `get_emission_angle` · По умолчанию `45.0`

Угол, под которым звук достигает слушателя без ослабления.

<a id="entry-c1bfbae2a0e8f9"></a>

### `emission_angle_enabled`

Тип `bool` · Запись `set_emission_angle_enabled` · Чтение `is_emission_angle_enabled` · По умолчанию `false`

Если `true`, звук должен быть ослаблен в соответствии с направлением звука.

<a id="entry-b88cb6b4ad46a7"></a>

### `emission_angle_filter_attenuation_db`

Тип `float` · Запись `set_emission_angle_filter_attenuation_db` · Чтение `get_emission_angle_filter_attenuation_db` · По умолчанию `-12.0`

Коэффициент затухания, используемый, если слушатель находится за пределами `emission_angle_degrees` и задан `emission_angle_enabled`, в децибелах.

<a id="entry-29e9bf0db55b6f"></a>

### `max_db`

Тип `float` · Запись `set_max_db` · Чтение `get_max_db` · По умолчанию `3.0`

Устанавливает абсолютный максимум уровня звука в децибелах.

<a id="entry-3ab7ca5fbb6970"></a>

### `max_distance`

Тип `float` · Запись `set_max_distance` · Чтение `get_max_distance` · По умолчанию `0.0`

Расстояние, за пределами которого звук больше не слышен. Действует только если установлено значение больше `0.0`. `max_distance` работает в паре с `unit_size`. Однако, в отличие от `unit_size`, поведение которого зависит от `attenuation_model`, `max_distance` всегда работает линейно. Это можно использовать для предотвращения необходимости микширования звука [AudioStreamPlayer3D](type-AudioStreamPlayer3D.md), когда слушатель находится далеко, что экономит ресурсы ЦП.

<a id="entry-2dd2ab13e8deca"></a>

### `max_polyphony`

Тип `int` · Запись `set_max_polyphony` · Чтение `get_max_polyphony` · По умолчанию `1`

Максимальное количество звуков, которые этот узел может воспроизводить одновременно. Воспроизведение дополнительных звуков после достижения этого значения приведет к отключению самых старых звуков.

<a id="entry-2381f892c0ee9e"></a>

### `panning_strength`

Тип `float` · Запись `set_panning_strength` · Чтение `get_panning_strength` · По умолчанию `1.0`

Масштабирует силу панорамирования для этого узла, умножая базовый `ProjectSettings.audio/general/3d_panning_strength` на этот коэффициент. Если произведение равно `0.0`, то стереопанорамирование отключено, а громкость одинакова для всех каналов. Если произведение равно `1.0`, то один из каналов будет отключен, когда звук расположен точно слева (или справа) от слушателя.
Двухканальные стереосистемы реализуют [стандарт WebAudio для панорамирования StereoPannerNode](https://webaudio.github.io/web-audio-api/#stereopanner-algorithm), где громкость равна косинусу половины угла азимута к уху.
Для других схем расположения динамиков, таких как 5.1 и 7.1, реализован алгоритм SPCAP (Speaker-Placement Correction Amplitude).

<a id="entry-adb4c7aad880bc"></a>

### `pitch_scale`

Тип `float` · Запись `set_pitch_scale` · Чтение `get_pitch_scale` · По умолчанию `1.0`

Высота тона и темп звука как множитель частоты дискретизации аудиосэмпла.

<a id="entry-e64823803e81da"></a>

### `playback_type`

Тип `int` · Запись `set_playback_type` · Чтение `get_playback_type` · Перечисление `AudioServer.PlaybackType` · По умолчанию `0`

Тип воспроизведения потокового проигрывателя. Если установлено значение, отличное от значения по умолчанию, будет принудительно выбран этот тип воспроизведения.

**experimental** 

<a id="entry-d61fbf3114407d"></a>

### `playing`

Тип `bool` · Запись `set_playing` · Чтение `is_playing` · По умолчанию `false`

Если `true`, звук воспроизводится или поставлен в очередь на воспроизведение (см. `play`).

<a id="entry-d0c513b7f747f2"></a>

### `stream`

Тип `AudioStream` · Запись `set_stream` · Чтение `get_stream`

Ресурс [AudioStream](type-AudioStream.md) для воспроизведения.

<a id="entry-2ac220c05c99a8"></a>

### `stream_paused`

Тип `bool` · Запись `set_stream_paused` · Чтение `get_stream_paused` · По умолчанию `false`

Если `true`, воспроизведение приостанавливается. Вы можете возобновить его, установив `stream_paused` на `false`.

<a id="entry-83c6b0298fb5ae"></a>

### `unit_size`

Тип `float` · Запись `set_unit_size` · Чтение `get_unit_size` · По умолчанию `10.0`

Фактор эффекта затухания. Более высокие значения делают звук слышимым на большем расстоянии.

<a id="entry-57ebb92a3fce0b"></a>

### `volume_db`

Тип `float` · Запись `set_volume_db` · Чтение `get_volume_db` · По умолчанию `0.0`

Базовый уровень звука до затухания, в децибелах.

<a id="entry-c7f99949e916b8"></a>

### `volume_linear`

Тип `float` · Запись `set_volume_linear` · Чтение `get_volume_linear`

Базовый уровень звука до затухания, как линейное значение.
**Примечание:** Этот член изменяет `volume_db` для удобства. Возвращаемое значение эквивалентно результату `@GlobalScope.db_to_linear` для `volume_db`. Установка этого члена эквивалентна установке `volume_db` на результат `@GlobalScope.linear_to_db` для значения.

## Сигналы

<a id="entry-a96f4e23d371dd"></a>

### `finished()`

Издается, когда прекращается воспроизведение звука.

## Константы и перечисления

<a id="entry-55437df6bd4fea"></a>

### `ATTENUATION_INVERSE_DISTANCE`

Значение `0` · Перечисление `AttenuationModel`

Ослабление громкости в зависимости от линейного расстояния.

<a id="entry-1193fd1b99894f"></a>

### `ATTENUATION_INVERSE_SQUARE_DISTANCE`

Значение `1` · Перечисление `AttenuationModel`

Ослабление громкости пропорционально квадрату расстояния.

<a id="entry-e8fb2afb8801a0"></a>

### `ATTENUATION_LOGARITHMIC`

Значение `2` · Перечисление `AttenuationModel`

Ослабление громкости в зависимости от логарифмического расстояния.

<a id="entry-7a7c5a539d0a0d"></a>

### `ATTENUATION_DISABLED`

Значение `3` · Перечисление `AttenuationModel`

Нет ослабления громкости в зависимости от расстояния. Звук все равно будет слышен позиционно, в отличие от [AudioStreamPlayer](type-AudioStreamPlayer.md). `ATTENUATION_DISABLED` можно объединить со значением `max_distance`, большим, чем `0.0`, чтобы добиться линейного затухания, привязанного к сфере определенного размера.

<a id="entry-28b114f2156e5f"></a>

### `DOPPLER_TRACKING_DISABLED`

Значение `0` · Перечисление `DopplerTracking`

Откл. доплеровского слежения.

<a id="entry-e05cdee7e46ab5"></a>

### `DOPPLER_TRACKING_IDLE_STEP`

Значение `1` · Перечисление `DopplerTracking`

Выполняет доплеровское отслеживание во время кадров процесса (см. `Node.NOTIFICATION_INTERNAL_PROCESS`).

<a id="entry-80c5d67a1d7fb9"></a>

### `DOPPLER_TRACKING_PHYSICS_STEP`

Значение `2` · Перечисление `DopplerTracking`

Выполняет доплеровское отслеживание во время физических кадров (см. `Node.NOTIFICATION_INTERNAL_PHYSICS_PROCESS`).

## Дополнительные методы в дампе Windows

<a id="entry-50006328a7468a"></a>

### `set_stream(stream: AudioStream) → void`

[audio_stream_player_3d.cpp, строка 599](../source/scene/c814a5c599e8d1.html#f14)

Записывает значение свойства `stream`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-6297fd8f2b7ac1"></a>

### `get_stream() → AudioStream`

[audio_stream_player_3d.cpp, строка 603](../source/scene/c814a5c599e8d1.html#f15)

Возвращает значение свойства `stream`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-4728988a3ba621"></a>

### `set_volume_db(volume_db: float) → void`

[audio_stream_player_3d.cpp, строка 607](../source/scene/c814a5c599e8d1.html#f16)

Записывает значение свойства `volume_db`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d17de52049e118"></a>

### `get_volume_db() → float`

[audio_stream_player_3d.cpp, строка 612](../source/scene/c814a5c599e8d1.html#f17)

Возвращает значение свойства `volume_db`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-4773081813f662"></a>

### `set_volume_linear(volume_linear: float) → void`

[audio_stream_player_3d.cpp, строка 616](../source/scene/c814a5c599e8d1.html#f18)

Записывает значение свойства `volume_linear`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-37a23c08290df9"></a>

### `get_volume_linear() → float`

[audio_stream_player_3d.cpp, строка 620](../source/scene/c814a5c599e8d1.html#f19)

Возвращает значение свойства `volume_linear`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-78eac4dd043037"></a>

### `set_unit_size(unit_size: float) → void`

[audio_stream_player_3d.cpp, строка 624](../source/scene/c814a5c599e8d1.html#f20)

Записывает значение свойства `unit_size`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-e5c137e55b0381"></a>

### `get_unit_size() → float`

[audio_stream_player_3d.cpp, строка 629](../source/scene/c814a5c599e8d1.html#f21)

Возвращает значение свойства `unit_size`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-740d7004fb23cb"></a>

### `set_max_db(max_db: float) → void`

[audio_stream_player_3d.cpp, строка 633](../source/scene/c814a5c599e8d1.html#f22)

Записывает значение свойства `max_db`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-1d931134c88412"></a>

### `get_max_db() → float`

[audio_stream_player_3d.cpp, строка 637](../source/scene/c814a5c599e8d1.html#f23)

Возвращает значение свойства `max_db`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-6c1c8de91387b5"></a>

### `set_pitch_scale(pitch_scale: float) → void`

[audio_stream_player_3d.cpp, строка 641](../source/scene/c814a5c599e8d1.html#f24)

Записывает значение свойства `pitch_scale`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-445fee1a4294e6"></a>

### `get_pitch_scale() → float`

[audio_stream_player_3d.cpp, строка 645](../source/scene/c814a5c599e8d1.html#f25)

Возвращает значение свойства `pitch_scale`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-df647663b850bc"></a>

### `is_playing() → bool`

[audio_stream_player_3d.cpp, строка 676](../source/scene/c814a5c599e8d1.html#f29)

Возвращает значение свойства `playing`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-35e270200a3f1f"></a>

### `set_bus(bus: StringName) → void`

[audio_stream_player_3d.cpp, строка 690](../source/scene/c814a5c599e8d1.html#f31)

Записывает значение свойства `bus`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-3884075d9f79c4"></a>

### `get_bus() → StringName`

[audio_stream_player_3d.cpp, строка 694](../source/scene/c814a5c599e8d1.html#f32)

Возвращает значение свойства `bus`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-213cb9fca58ad2"></a>

### `set_autoplay(enable: bool) → void`

[audio_stream_player_3d.cpp, строка 698](../source/scene/c814a5c599e8d1.html#f33)

Записывает значение свойства `autoplay`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-ee489a7a0fe57e"></a>

### `is_autoplay_enabled() → bool`

[audio_stream_player_3d.cpp, строка 702](../source/scene/c814a5c599e8d1.html#f34)

Возвращает значение свойства `autoplay`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-d63274413dc068"></a>

### `set_playing(enable: bool) → void`

Записывает значение свойства `playing`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-57338fb11a1a70"></a>

### `set_max_distance(meters: float) → void`

[audio_stream_player_3d.cpp, строка 714](../source/scene/c814a5c599e8d1.html#f37)

Записывает значение свойства `max_distance`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-f17d3cd70285d7"></a>

### `get_max_distance() → float`

[audio_stream_player_3d.cpp, строка 720](../source/scene/c814a5c599e8d1.html#f38)

Возвращает значение свойства `max_distance`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-d2a5f3ad29fc03"></a>

### `set_area_mask(mask: int) → void`

[audio_stream_player_3d.cpp, строка 724](../source/scene/c814a5c599e8d1.html#f39)

Записывает значение свойства `area_mask`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-59879bb1b6eae0"></a>

### `get_area_mask() → int`

[audio_stream_player_3d.cpp, строка 728](../source/scene/c814a5c599e8d1.html#f40)

Возвращает значение свойства `area_mask`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-5c6846e4fcc4d4"></a>

### `set_emission_angle(degrees: float) → void`

[audio_stream_player_3d.cpp, строка 741](../source/scene/c814a5c599e8d1.html#f43)

Записывает значение свойства `emission_angle_degrees`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-5c445e45e0f711"></a>

### `get_emission_angle() → float`

[audio_stream_player_3d.cpp, строка 747](../source/scene/c814a5c599e8d1.html#f44)

Возвращает значение свойства `emission_angle_degrees`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-fd63aa4c6f9c26"></a>

### `set_emission_angle_enabled(enabled: bool) → void`

[audio_stream_player_3d.cpp, строка 732](../source/scene/c814a5c599e8d1.html#f41)

Записывает значение свойства `emission_angle_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-35f59044357e29"></a>

### `is_emission_angle_enabled() → bool`

[audio_stream_player_3d.cpp, строка 737](../source/scene/c814a5c599e8d1.html#f42)

Возвращает значение свойства `emission_angle_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-9b2ce0b694a518"></a>

### `set_emission_angle_filter_attenuation_db(db: float) → void`

[audio_stream_player_3d.cpp, строка 751](../source/scene/c814a5c599e8d1.html#f45)

Записывает значение свойства `emission_angle_filter_attenuation_db`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-7de63a5a7402e7"></a>

### `get_emission_angle_filter_attenuation_db() → float`

[audio_stream_player_3d.cpp, строка 755](../source/scene/c814a5c599e8d1.html#f46)

Возвращает значение свойства `emission_angle_filter_attenuation_db`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-6a1d24ef5f66df"></a>

### `set_attenuation_filter_cutoff_hz(degrees: float) → void`

[audio_stream_player_3d.cpp, строка 759](../source/scene/c814a5c599e8d1.html#f47)

Записывает значение свойства `attenuation_filter_cutoff_hz`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-9c965c6a37b313"></a>

### `get_attenuation_filter_cutoff_hz() → float`

[audio_stream_player_3d.cpp, строка 763](../source/scene/c814a5c599e8d1.html#f48)

Возвращает значение свойства `attenuation_filter_cutoff_hz`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-1558273e7a4525"></a>

### `set_attenuation_filter_db(db: float) → void`

[audio_stream_player_3d.cpp, строка 767](../source/scene/c814a5c599e8d1.html#f49)

Записывает значение свойства `attenuation_filter_db`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-6ccf0cfa109235"></a>

### `get_attenuation_filter_db() → float`

[audio_stream_player_3d.cpp, строка 771](../source/scene/c814a5c599e8d1.html#f50)

Возвращает значение свойства `attenuation_filter_db`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-b7a4163a4a5285"></a>

### `set_attenuation_model(model: enum::AudioStreamPlayer3D.AttenuationModel) → void`

[audio_stream_player_3d.cpp, строка 775](../source/scene/c814a5c599e8d1.html#f51)

Записывает значение свойства `attenuation_model`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-2735a6d3c0bf7f"></a>

### `get_attenuation_model() → enum::AudioStreamPlayer3D.AttenuationModel`

[audio_stream_player_3d.cpp, строка 781](../source/scene/c814a5c599e8d1.html#f52)

Возвращает значение свойства `attenuation_model`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-5311b60f6ab200"></a>

### `set_doppler_tracking(mode: enum::AudioStreamPlayer3D.DopplerTracking) → void`

[audio_stream_player_3d.cpp, строка 785](../source/scene/c814a5c599e8d1.html#f53)

Записывает значение свойства `doppler_tracking`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-1187384fa1ae66"></a>

### `get_doppler_tracking() → enum::AudioStreamPlayer3D.DopplerTracking`

[audio_stream_player_3d.cpp, строка 803](../source/scene/c814a5c599e8d1.html#f54)

Возвращает значение свойства `doppler_tracking`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-90b39c6e7dca78"></a>

### `set_stream_paused(pause: bool) → void`

[audio_stream_player_3d.cpp, строка 807](../source/scene/c814a5c599e8d1.html#f55)

Записывает значение свойства `stream_paused`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-967c334de5fe36"></a>

### `get_stream_paused() → bool`

[audio_stream_player_3d.cpp, строка 811](../source/scene/c814a5c599e8d1.html#f56)

Возвращает значение свойства `stream_paused`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-38f707e7122541"></a>

### `set_max_polyphony(max_polyphony: int) → void`

[audio_stream_player_3d.cpp, строка 823](../source/scene/c814a5c599e8d1.html#f59)

Записывает значение свойства `max_polyphony`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-872fff66008493"></a>

### `get_max_polyphony() → int`

[audio_stream_player_3d.cpp, строка 827](../source/scene/c814a5c599e8d1.html#f60)

Возвращает значение свойства `max_polyphony`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-3bc90adfc10c5a"></a>

### `set_panning_strength(panning_strength: float) → void`

[audio_stream_player_3d.cpp, строка 831](../source/scene/c814a5c599e8d1.html#f61)

Записывает значение свойства `panning_strength`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-bb8ff439875f9e"></a>

### `get_panning_strength() → float`

[audio_stream_player_3d.cpp, строка 836](../source/scene/c814a5c599e8d1.html#f62)

Возвращает значение свойства `panning_strength`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-ba29dab2444f9b"></a>

### `set_playback_type(playback_type: enum::AudioServer.PlaybackType) → void`

[audio_stream_player_3d.cpp, строка 844](../source/scene/c814a5c599e8d1.html#f64)

Записывает значение свойства `playback_type`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-09cf4af15ac9ac"></a>

### `get_playback_type() → enum::AudioServer.PlaybackType`

[audio_stream_player_3d.cpp, строка 840](../source/scene/c814a5c599e8d1.html#f63)

Возвращает значение свойства `playback_type`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/3d/audio_stream_player_3d.compat.inc](../source/scene/dae3af77c068f6.html)
- [scene/3d/audio_stream_player_3d.cpp](../source/scene/c814a5c599e8d1.html)
- [scene/3d/audio_stream_player_3d.h](../source/scene/2c84b44f1cc40f.html)
