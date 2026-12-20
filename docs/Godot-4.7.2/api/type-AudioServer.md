# AudioServer

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/AudioServer.xml)

Серверный интерфейс для низкоуровневого доступа к звуку.

[AudioServer](type-AudioServer.md) — это низкоуровневый серверный интерфейс для доступа к аудио. Он отвечает за создание сэмплов данных (воспроизводимого аудио), а также за их воспроизведение через голосовой интерфейс.

core · Создание экземпляра через ClassDB доступно

## Руководства

- [Audio buses](../manual/tutorials/audio/audio_buses.html)
- [Audio Device Changer Demo](https://godotengine.org/asset-library/asset/2758)
- [Audio Microphone Record Demo](https://godotengine.org/asset-library/asset/2760)
- [Audio Spectrum Visualizer Demo](https://godotengine.org/asset-library/asset/2762)

## Методы

<a id="entry-1fc63ecbb5f5a0"></a>

### `add_bus(at_position: int = -1) → void`

[audio_server.cpp, строка 873](../source/servers/231a4ec4e4b696.html#f36)

Добавляет шину в `at_position`.

<a id="entry-ea2142d6ab9727"></a>

### `add_bus_effect(bus_idx: int, effect: AudioEffect, at_position: int = -1) → void`

[audio_server.cpp, строка 1119](../source/servers/231a4ec4e4b696.html#f56)

Добавляет эффект [AudioEffect](type-AudioEffect.md) к шине `bus_idx` в `at_position`.

<a id="entry-2af8d2540888a2"></a>

### `generate_bus_layout() → AudioBusLayout`

[audio_server.cpp, строка 1816](../source/servers/231a4ec4e4b696.html#f112)

Модификаторы `const`

Генерирует [AudioBusLayout](type-AudioBusLayout.md) с использованием доступных шин и эффектов.

<a id="entry-00bc48f85016a3"></a>

### `get_bus_channels(bus_idx: int) → int`

[audio_server.cpp, строка 1040](../source/servers/231a4ec4e4b696.html#f46)

Модификаторы `const`

Возвращает количество каналов шины по индексу `bus_idx`.

<a id="entry-dccf33c15659a2"></a>

### `get_bus_effect(bus_idx: int, effect_idx: int) → AudioEffect`

[audio_server.cpp, строка 1173](../source/servers/231a4ec4e4b696.html#f60)

Возвращает [AudioEffect](type-AudioEffect.md) в позиции `effect_idx` на шине `bus_idx`.

<a id="entry-cdeb5ad531937c"></a>

### `get_bus_effect_count(bus_idx: int) → int`

[audio_server.cpp, строка 1159](../source/servers/231a4ec4e4b696.html#f58)

Возвращает количество эффектов на шине в `bus_idx`.

<a id="entry-9d687308cd68e4"></a>

### `get_bus_effect_instance(bus_idx: int, effect_idx: int, channel: int = 0) → AudioEffectInstance`

[audio_server.cpp, строка 1165](../source/servers/231a4ec4e4b696.html#f59)

Возвращает [AudioEffectInstance](type-AudioEffectInstance.md), назначенный заданным индексам шины и эффекта (и, возможно, канала).

<a id="entry-7010f10a143c2b"></a>

### `get_bus_index(bus_name: StringName) → int`

[audio_server.cpp, строка 1008](../source/servers/231a4ec4e4b696.html#f41)

Модификаторы `const`

Возвращает индекс шины с именем `bus_name`. Возвращает `-1`, если шины с указанным именем не существует.

<a id="entry-3f449fa028cf91"></a>

### `get_bus_name(bus_idx: int) → String`

[audio_server.cpp, строка 1003](../source/servers/231a4ec4e4b696.html#f40)

Модификаторы `const`

Возвращает имя шины с индексом `bus_idx`.

<a id="entry-a79fb28c07106c"></a>

### `get_bus_peak_volume_left_db(bus_idx: int, channel: int) → float`

[audio_server.cpp, строка 1208](../source/servers/231a4ec4e4b696.html#f64)

Модификаторы `const`

Возвращает пиковую громкость левого динамика с индексом шины `bus_idx` и индексом канала `channel`.

<a id="entry-37bd346ed0c01b"></a>

### `get_bus_peak_volume_right_db(bus_idx: int, channel: int) → float`

[audio_server.cpp, строка 1215](../source/servers/231a4ec4e4b696.html#f65)

Модификаторы `const`

Возвращает пиковую громкость правого динамика с индексом шины `bus_idx` и индексом канала `channel`.

<a id="entry-ac136bc120aefb"></a>

### `get_bus_send(bus_idx: int) → StringName`

[audio_server.cpp, строка 1055](../source/servers/231a4ec4e4b696.html#f48)

Модификаторы `const`

Возвращает имя шины, на которую отправляет данные шина с индексом `bus_idx`.

<a id="entry-adc4fc0c3e8501"></a>

### `get_bus_volume_db(bus_idx: int) → float`

[audio_server.cpp, строка 1027](../source/servers/231a4ec4e4b696.html#f43)

Модификаторы `const`

Возвращает громкость шины по индексу `bus_idx` в дБ.

<a id="entry-c183dbfbe6b877"></a>

### `get_bus_volume_linear(bus_idx: int) → float`

[audio_server.cpp, строка 1036](../source/servers/231a4ec4e4b696.html#f45)

Модификаторы `const`

Возвращает громкость шины по индексу `bus_idx` как линейное значение.
**Примечание:** Возвращаемое значение эквивалентно результату `@GlobalScope.db_to_linear` на результате `get_bus_volume_db`.

<a id="entry-dfcf6b08f54dc9"></a>

### `get_driver_name() → String`

[audio_server.cpp, строка 1498](../source/servers/231a4ec4e4b696.html#f83)

Модификаторы `const`

Возвращает имя текущего аудиодрайвера. Значение по умолчанию обычно зависит от операционной системы, но может быть переопределено с помощью `--audio-driver` [аргумента командной строки](../manual/tutorials/editor/command_line_tutorial.html). `--headless` также автоматически устанавливает аудиодрайвер в `Dummy`. См. также `ProjectSettings.audio/driver/driver`.

<a id="entry-0b548567ee3573"></a>

### `get_input_buffer_length_frames() → int`

[audio_server.cpp, строка 1894](../source/servers/231a4ec4e4b696.html#f121)

Возвращает абсолютный размер буфера входного сигнала микрофона. Он устанавливается равным кратному значению задержки звука и может использоваться для оценки минимальной скорости, с которой необходимо получать кадры.

**experimental** 

<a id="entry-545ab12991efea"></a>

### `get_input_device_list() → PackedStringArray`

[audio_server.cpp, строка 1852](../source/servers/231a4ec4e4b696.html#f116)

Возвращает имена всех аудиовходных устройств, обнаруженных в системе.
**Примечание:** `ProjectSettings.audio/driver/enable_input` должен быть `true` для работы аудиовхода. См. также описание этого параметра для предупреждений, связанных с разрешениями и настройками конфиденциальности операционной системы.

<a id="entry-b2d2bb0a407a55"></a>

### `get_input_frames(frames: int) → PackedVector2Array`

[audio_server.cpp, строка 1902](../source/servers/231a4ec4e4b696.html#f122)

Возвращает [PackedVector2Array](type-PackedVector2Array.md), содержащий ровно `frames` аудиосэмплов из внутреннего буфера микрофона, если он доступен; в противном случае возвращает пустой [PackedVector2Array](type-PackedVector2Array.md).
Буфер заполняется со скоростью `get_input_mix_rate` кадров в секунду, если `set_input_device_active` успешно установлен в `true`.
Сэмплы представляют собой знаковые значения PCM с плавающей запятой в диапазоне от `-1` до `1`.

**experimental** 

<a id="entry-8064cd85af7342"></a>

### `get_input_frames_available() → int`

[audio_server.cpp, строка 1883](../source/servers/231a4ec4e4b696.html#f120)

Возвращает количество кадров, доступных для чтения с помощью метода `get_input_frames`.

**experimental** 

<a id="entry-cde4e6c4cc11fd"></a>

### `get_input_mix_rate() → float`

[audio_server.cpp, строка 1683](../source/servers/231a4ec4e4b696.html#f96)

Модификаторы `const`

Возвращает частоту дискретизации на входе [AudioServer](type-AudioServer.md).

<a id="entry-0ac269719e8665"></a>

### `get_mix_rate() → float`

[audio_server.cpp, строка 1679](../source/servers/231a4ec4e4b696.html#f95)

Модификаторы `const`

Возвращает частоту дискретизации на выходе [AudioServer](type-AudioServer.md).

<a id="entry-e73c60c17c9169"></a>

### `get_output_device_list() → PackedStringArray`

[audio_server.cpp, строка 1840](../source/servers/231a4ec4e4b696.html#f113)

Возвращает имена всех устройств вывода звука, обнаруженных в системе.

<a id="entry-7efe0eec585897"></a>

### `get_output_latency() → float`

[audio_server.cpp, строка 1695](../source/servers/231a4ec4e4b696.html#f99)

Модификаторы `const`

Возвращает эффективную задержку вывода аудиодрайвера. Она основана на `ProjectSettings.audio/driver/output_latency`, но точное возвращаемое значение будет отличаться в зависимости от операционной системы и аудиодрайвера.
**Примечание:** Это может быть затратно; не рекомендуется вызывать `get_output_latency` каждый кадр.

<a id="entry-b63290632dcaf8"></a>

### `get_speaker_mode() → int`

[audio_server.cpp, строка 1675](../source/servers/231a4ec4e4b696.html#f94)

Модификаторы `const`

Перечисление результата `AudioServer.SpeakerMode`

Возвращает конфигурацию динамиков.

<a id="entry-84fac70501a880"></a>

### `get_time_since_last_mix() → float`

[audio_server.cpp, строка 1703](../source/servers/231a4ec4e4b696.html#f101)

Модификаторы `const`

Возвращает относительное время в секундах с момента последнего микса.

<a id="entry-02f4387db1ec4d"></a>

### `get_time_to_next_mix() → float`

[audio_server.cpp, строка 1699](../source/servers/231a4ec4e4b696.html#f100)

Модификаторы `const`

Возвращает относительное время до следующего микса в секундах.

<a id="entry-17cb159a62c480"></a>

### `is_bus_bypassing_effects(bus_idx: int) → bool`

[audio_server.cpp, строка 1100](../source/servers/231a4ec4e4b696.html#f54)

Модификаторы `const`

Если `true`, шина с индексом `bus_idx` обходит эффекты.

<a id="entry-e1f043e440df9c"></a>

### `is_bus_effect_enabled(bus_idx: int, effect_idx: int) → bool`

[audio_server.cpp, строка 1202](../source/servers/231a4ec4e4b696.html#f63)

Модификаторы `const`

Если `true`, эффект с индексом `effect_idx` на шине с индексом `bus_idx` включен.

<a id="entry-5f433a948a71ce"></a>

### `is_bus_mute(bus_idx: int) → bool`

[audio_server.cpp, строка 1086](../source/servers/231a4ec4e4b696.html#f52)

Модификаторы `const`

Если `true`, шина с индексом `bus_idx` отключается.

<a id="entry-271c3f11328735"></a>

### `is_bus_solo(bus_idx: int) → bool`

[audio_server.cpp, строка 1070](../source/servers/231a4ec4e4b696.html#f50)

Модификаторы `const`

Если `true`, шина с индексом `bus_idx` находится в одиночном режиме.

<a id="entry-a9f662979b22c2"></a>

### `is_stream_registered_as_sample(stream: AudioStream) → bool`

[audio_server.cpp, строка 1965](../source/servers/231a4ec4e4b696.html#f126)

Если `true`, поток регистрируется как образец. Движку не придется регистрировать его перед воспроизведением образца.
Если `false`, поток придется регистрировать перед его воспроизведением. Чтобы предотвратить скачки задержек, зарегистрируйте поток как образец с помощью `register_stream_as_sample`.

**experimental** 

<a id="entry-962ba11123b7a2"></a>

### `lock() → void`

[audio_server.cpp, строка 1667](../source/servers/231a4ec4e4b696.html#f92)

Блокирует основной цикл аудиодрайвера.
**Примечание:** Не забудьте разблокировать его после этого.

<a id="entry-d8d031d031d81b"></a>

### `move_bus(index: int, to_index: int) → void`

[audio_server.cpp, строка 929](../source/servers/231a4ec4e4b696.html#f37)

Перемещает шину с индекса `index` на индекс `to_index`.

<a id="entry-7cd45ffb895f39"></a>

### `register_stream_as_sample(stream: AudioStream) → void`

[audio_server.cpp, строка 1970](../source/servers/231a4ec4e4b696.html#f127)

Принудительно регистрирует поток как образец.
**Примечание:** При вызове этого метода могут возникать скачки задержки, особенно в однопоточных сборках. Рекомендуется вызывать этот метод во время загрузки ресурсов, где скачок задержки может быть замаскирован, вместо регистрации образца непосредственно перед его воспроизведением.

**experimental** 

<a id="entry-2be2aa720bfd51"></a>

### `remove_bus(index: int) → void`

[audio_server.cpp, строка 856](../source/servers/231a4ec4e4b696.html#f35)

Удаляет шину с индексом `index`.

<a id="entry-ae0e53913caf45"></a>

### `remove_bus_effect(bus_idx: int, effect_idx: int) → void`

[audio_server.cpp, строка 1146](../source/servers/231a4ec4e4b696.html#f57)

Удаляет эффект с индексом `effect_idx` из шины с индексом `bus_idx`.

<a id="entry-4a55090aa64b0e"></a>

### `set_bus_bypass_effects(bus_idx: int, enable: bool) → void`

[audio_server.cpp, строка 1092](../source/servers/231a4ec4e4b696.html#f53)

Если `true`, шина с индексом `bus_idx` обходит эффекты.

<a id="entry-6ad4d8b6133610"></a>

### `set_bus_effect_enabled(bus_idx: int, effect_idx: int, enabled: bool) → void`

[audio_server.cpp, строка 1193](../source/servers/231a4ec4e4b696.html#f62)

Если `true`, эффект с индексом `effect_idx` на шине с индексом `bus_idx` включен.

<a id="entry-0640d86bd30cb6"></a>

### `set_bus_layout(bus_layout: AudioBusLayout) → void`

[audio_server.cpp, строка 1754](../source/servers/231a4ec4e4b696.html#f111)

Перезаписывает текущий используемый [AudioBusLayout](type-AudioBusLayout.md).

<a id="entry-f5ad5b1a0541a1"></a>

### `set_bus_mute(bus_idx: int, enable: bool) → void`

[audio_server.cpp, строка 1076](../source/servers/231a4ec4e4b696.html#f51)

Если `true`, шина с индексом `bus_idx` отключается.

<a id="entry-53d9cb6a326406"></a>

### `set_bus_name(bus_idx: int, name: String) → void`

[audio_server.cpp, строка 959](../source/servers/231a4ec4e4b696.html#f39)

Устанавливает имя шины с индексом `bus_idx` на `name`.

<a id="entry-0ac4398d860c51"></a>

### `set_bus_send(bus_idx: int, send: StringName) → void`

[audio_server.cpp, строка 1045](../source/servers/231a4ec4e4b696.html#f47)

Подключает выход шины `bus_idx` к шине с именем `send`.

<a id="entry-3e263e8f0e7e15"></a>

### `set_bus_solo(bus_idx: int, enable: bool) → void`

[audio_server.cpp, строка 1060](../source/servers/231a4ec4e4b696.html#f49)

Если `true`, шина с индексом `bus_idx` находится в одиночном режиме.

<a id="entry-9b108f57ce1ae2"></a>

### `set_bus_volume_db(bus_idx: int, volume_db: float) → void`

[audio_server.cpp, строка 1017](../source/servers/231a4ec4e4b696.html#f42)

Устанавливает громкость в децибелах шины с индексом `bus_idx` на `volume_db`.

<a id="entry-565f3346edfabd"></a>

### `set_bus_volume_linear(bus_idx: int, volume_linear: float) → void`

[audio_server.cpp, строка 1032](../source/servers/231a4ec4e4b696.html#f44)

Устанавливает громкость как линейное значение шины с индексом `bus_idx` по `volume_linear`.
**Примечание:** Использование этого метода эквивалентно вызову `set_bus_volume_db` с результатом `@GlobalScope.linear_to_db` для значения.

<a id="entry-972dc783e2a94b"></a>

### `set_enable_tagging_used_audio_streams(enable: bool) → void`

[audio_server.cpp, строка 1929](../source/servers/231a4ec4e4b696.html#f123)

Если установлено значение `true`, все экземпляры [AudioStreamPlayback](type-AudioStreamPlayback.md) будут вызывать `AudioStreamPlayback._tag_used_streams` на каждом шаге микширования.
**Примечание:** Это включено по умолчанию в редакторе, так как используется плагинами редактора для предпросмотра аудиопотока.

<a id="entry-1864af73346a1a"></a>

### `set_input_device_active(active: bool) → int`

[audio_server.cpp, строка 1864](../source/servers/231a4ec4e4b696.html#f119)

Перечисление результата `Error`

Если `active` равно `true`, запускает поток входного сигнала с микрофона, указанный в `input_device`, или возвращает ошибку в случае сбоя.
Если `active` равно `false`, останавливает поток входного сигнала, если он запущен.

**experimental** 

<a id="entry-250102b3267362"></a>

### `swap_bus_effects(bus_idx: int, effect_idx: int, by_effect_idx: int) → void`

[audio_server.cpp, строка 1180](../source/servers/231a4ec4e4b696.html#f61)

Меняет местами два эффекта в шине `bus_idx`.

<a id="entry-c2a4c4a0a5f5dc"></a>

### `unlock() → void`

[audio_server.cpp, строка 1671](../source/servers/231a4ec4e4b696.html#f93)

Разблокирует основной цикл аудиодрайвера. (После блокировки его всегда следует разблокировать.)

## Свойства

<a id="entry-9843b297abbf57"></a>

### `bus_count`

Тип `int` · Запись `set_bus_count` · Чтение `get_bus_count` · По умолчанию `1`

Количество доступных аудиошин.

<a id="entry-4b39b4a4de5626"></a>

### `input_device`

Тип `String` · Запись `set_input_device` · Чтение `get_input_device` · По умолчанию `"Default"`

Имя текущего устройства для аудиовхода (см. `get_input_device_list`). В системах с несколькими аудиовходами (например, аналоговыми, USB и HDMI аудио) это можно использовать для выбора устройства аудиовхода. Значение `"Default"` будет записывать звук на общесистемном аудиовходе по умолчанию. Если задано недопустимое имя устройства, значение будет возвращено к `"Default"`.
**Примечание:** `ProjectSettings.audio/driver/enable_input` должно быть `true` для работы аудиовхода. См. также описание этого параметра для предостережений, связанных с разрешениями и настройками конфиденциальности операционной системы.

<a id="entry-5c920ccc9f3553"></a>

### `output_device`

Тип `String` · Запись `set_output_device` · Чтение `get_output_device` · По умолчанию `"Default"`

Имя текущего устройства для аудиовыхода (см. `get_output_device_list`). В системах с несколькими аудиовыходами (например, аналоговым, USB и HDMI аудио) это можно использовать для выбора устройства аудиовыхода. Значение `"Default"` будет воспроизводить звук на общесистемном аудиовыходе по умолчанию. Если задано недопустимое имя устройства, значение будет возвращено к `"Default"`.

<a id="entry-3a82c6d4bbe743"></a>

### `playback_speed_scale`

Тип `float` · Запись `set_playback_speed_scale` · Чтение `get_playback_speed_scale` · По умолчанию `1.0`

Масштабирует скорость воспроизведения звука (например, если установить его на `0.5`, звук будет воспроизводиться с половинной скоростью). См. также `Engine.time_scale`, чтобы повлиять на общую скорость симуляции, которая не зависит от `AudioServer.playback_speed_scale`.

## Сигналы

<a id="entry-adb443612b4eae"></a>

### `bus_layout_changed()`

Издается при добавлении, удалении или перемещении аудиошины.

<a id="entry-80ed1ea550d95a"></a>

### `bus_renamed(bus_index: int, old_name: StringName, new_name: StringName)`

Вызывается, когда аудиошина в `bus_index` переименовывается из `old_name` в `new_name`.

## Константы и перечисления

<a id="entry-72ee94243413b4"></a>

### `SPEAKER_MODE_STEREO`

Значение `0` · Перечисление `SpeakerMode`

Обнаруживает двух или менее говорящих.

<a id="entry-142acb870f7fee"></a>

### `SPEAKER_SURROUND_31`

Значение `1` · Перечисление `SpeakerMode`

Обнаружена конфигурация объемного звучания 3.1.

<a id="entry-576898981a65ae"></a>

### `SPEAKER_SURROUND_51`

Значение `2` · Перечисление `SpeakerMode`

Обнаружена 5.1-канальная система объемного звучания.

<a id="entry-23ad3a9ec21195"></a>

### `SPEAKER_SURROUND_71`

Значение `3` · Перечисление `SpeakerMode`

Обнаружена конфигурация объемного звучания 7.1 каналов.

<a id="entry-b9dcf7552eb32d"></a>

### `PLAYBACK_TYPE_DEFAULT`

Значение `0` · Перечисление `PlaybackType`

Воспроизведение будет считаться воспроизведением типа, объявленного в `ProjectSettings.audio/general/default_playback_type`.

**experimental** 

<a id="entry-ae43ecb7c4733b"></a>

### `PLAYBACK_TYPE_STREAM`

Значение `1` · Перечисление `PlaybackType`

Принудительно рассматривать воспроизведение как поток.

**experimental** 

<a id="entry-dd13cd13e23012"></a>

### `PLAYBACK_TYPE_SAMPLE`

Значение `2` · Перечисление `PlaybackType`

Принудительно считать воспроизведение образцом. Это может обеспечить меньшую задержку и более стабильное воспроизведение (с меньшим риском потрескивания звука) за счет меньшей гибкости.
**Примечание:** В настоящее время поддерживается только на веб-платформе.
**Примечание:** [AudioEffect](type-AudioEffect.md)-ы не поддерживаются, когда воспроизведение рассматривается как образец.

**experimental** 

<a id="entry-666c2b4830dfc3"></a>

### `PLAYBACK_TYPE_MAX`

Значение `3` · Перечисление `PlaybackType`

Представляет размер перечисления `PlaybackType`.

**experimental** 

## Дополнительные методы в дампе Windows

<a id="entry-532c8d818d6b56"></a>

### `set_bus_count(amount: int) → void`

[audio_server.cpp, строка 794](../source/servers/231a4ec4e4b696.html#f34)

Записывает значение свойства `bus_count`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-f42532eb32b252"></a>

### `get_bus_count() → int`

[audio_server.cpp, строка 955](../source/servers/231a4ec4e4b696.html#f38)

Возвращает значение свойства `bus_count`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-7b6a702ddd71f9"></a>

### `set_playback_speed_scale(scale: float) → void`

[audio_server.cpp, строка 1229](../source/servers/231a4ec4e4b696.html#f67)

Записывает значение свойства `playback_speed_scale`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d954af85d94604"></a>

### `get_playback_speed_scale() → float`

[audio_server.cpp, строка 1235](../source/servers/231a4ec4e4b696.html#f68)

Возвращает значение свойства `playback_speed_scale`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-3abcb3a6c0a3fc"></a>

### `get_output_device() → String`

[audio_server.cpp, строка 1844](../source/servers/231a4ec4e4b696.html#f114)

Возвращает значение свойства `output_device`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-c3f31cf3e79802"></a>

### `set_output_device(name: String) → void`

[audio_server.cpp, строка 1848](../source/servers/231a4ec4e4b696.html#f115)

Записывает значение свойства `output_device`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-170c3fb8d13ab3"></a>

### `get_input_device() → String`

[audio_server.cpp, строка 1856](../source/servers/231a4ec4e4b696.html#f117)

Возвращает значение свойства `input_device`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-3eb753cac0998d"></a>

### `set_input_device(name: String) → void`

[audio_server.cpp, строка 1860](../source/servers/231a4ec4e4b696.html#f118)

Записывает значение свойства `input_device`. Ограничения и смысл значения приведены в описании свойства выше.

## Реализация в исходниках

- [servers/audio/audio_server.cpp](../source/servers/231a4ec4e4b696.html)
- [servers/audio/audio_server.h](../source/servers/c1ad70806ee499.html)
