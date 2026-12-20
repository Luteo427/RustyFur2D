# Asset Management / Audio

[Алфавитный указатель](../Функции.md)

## audio_bus_clear_emitters

`audio_bus_clear_emitters(bus)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция возвращает всех источников выбросов, связанных с данным автобусом, к основному автобусу.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `bus` | `Struct.AudioBus` | Обязательный | Аудиовизуальный автобус, из которого должны быть очищены источники. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function relinks all of the emitters linked to the given bus back to the main bus.

`bus` — The audio bus whose emitters should be cleared.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Автобус, не имеющий под собой никаких источников выбросов, не обрабатывается.

[Карточка темы](../Темы/Asset_Management-Audio.md#p-fc1b5f2e1af3) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Effects/audio_bus_clear_emitters.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Effects/audio_bus_clear_emitters.htm)

## audio_bus_create

`audio_bus_create()` → `Struct.AudioBus`

**Статус** — Pure=`false`.

Эта функция создает и возвращает новый аудиоавтобус struct, который может быть модифицирован для настройки свойств автобуса и добавления звукового эффекта к нему.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function creates and returns a new audio bus struct, which can be modified to configure the bus' properties and to add audio effects to it.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ: Звуковой автобус, созданный пользователем, будет собираться в мусоре, когда он не содержит ссылок и любые связанные источники уничтожаются, и как таковой не существует функции "разрушения" или "свободного" для аудиоавтобусов.
- Звук будет иметь любые эффекты от emitter1_bus, примененных сначала, а затем от fromaudio_bus_main.

[Карточка темы](../Темы/Asset_Management-Audio.md#p-80e5ece69212) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Effects/audio_bus_create.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Effects/audio_bus_create.htm)

## audio_bus_get_emitters

`audio_bus_get_emitters(bus)` → `Array[Id.AudioEmitter]`

**Статус** — Pure=`true`.

Эта функция возвращает набор всех аудиоизлучателей, связанных с данным аудиоавтобусом.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `bus` | `Struct.AudioBus` | Обязательный | Аудиовизуальный автобус, из которого должны быть возвращены источники. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns an array of all of the audio emitters linked to a given audio bus.

`bus` — The audio bus whose emitters should be returned.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Для получения звукового автобуса, к которому подключен звукоизлучатель, используйте audio_emitter_get_bus.

[Карточка темы](../Темы/Asset_Management-Audio.md#p-e7f176500b2e) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Effects/audio_bus_get_emitters.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Effects/audio_bus_get_emitters.htm)

## audio_channel_num

`audio_channel_num(num)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно установить количество аудиоканалов, доступных для воспроизведения звука в GameMaker году.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `num` | `Real` | Обязательный | Количество имеющихся аудиоканалов (невыполнение 128). |

Подсказка имён компилятора — `audio_channel_num(numchannels)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can set how many audio channels are available for playing audio in GameMaker.

`num` — Number of available audio channels (default is 128).

</details>

**Особенности применения**

- TIP Вы можете использовать эту функцию для оптимизации вашей игры для устройств как меньшее число каналов для звука чем лучше, но помните, что это может также вызвать заметное отключение некоторых звуков, если многие из них будут воспроизведены одновременно.
- Эта функция представляет собой функцию конфигурации звукового двигателя и прекращает играть все звуки, когда они называются (т.е. audio_stop_all). В идеале ее не следует называть, когда звуки уже играют, если только вы, например, не используете это в качестве регулируемой настройки в вашей игре.
- Это в основном означает количество звуков (или звуковых объектных аналогов или голосов), которые могут быть воспроизведены одновременно.
- Вы можете пройти 0, чтобы отключить звуковой воспроизведение.

[Карточка темы](../Темы/Asset_Management-Audio.md#p-4c560b982c02) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_channel_num.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_channel_num.htm)

## audio_create_buffer_sound

`audio_create_buffer_sound(bufferId, bufferFormat, bufferRate, bufferOffset, bufferLength, bufferChannels)` → `Asset.GMSound`

**Статус** — Pure=`false`.

С помощью функции можно создать новый звук из содержимого буфера.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `bufferId` | `Id.Buffer` | Обязательный | Идентификатор буфера, который нужно использовать. |
| `bufferFormat` | `Constant.BufferDataType` | Обязательный | Формат данных в буфере (buffer_u8 или buffer_s16). |
| `bufferRate` | `Real` | Обязательный | Скорость отбора данных в буфере. |
| `bufferOffset` | `Real` | Обязательный | Зачет в буфер для чтения данных выборки из (в байтах). |
| `bufferLength` | `Real` | Обязательный | Длина буфера (число байтов аудиоданных, исключая заголовок). |
| `bufferChannels` | `Constant.AudioChannelType` | Обязательный | Каналы использования (audio_mono, audio_stereo или audio_3D). |

Подсказка имён компилятора — `audio_create_buffer_sound( bufferId, format, rate, offset, length, channels )`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can create a new sound from the contents of a buffer.

`bufferId` — The ID of the buffer to use.

`bufferFormat` — The format of the data in the buffer (buffer_u8 or buffer_s16).

`bufferRate` — The sample rate of the data in the buffer.

`bufferOffset` — The offset into the buffer to read the sample data from (in bytes).

`bufferLength` — The length of the buffer (the number of bytes of audio data, excluding the header).

`bufferChannels` — The channels to use (audio_mono, audio_stereo or audio_3D).

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ: Вы не можете пропустить буфер типа buffer_grow в эту функцию.
- ), и в него были добавлены или загружены данные.
- Также нужно предоставить количество образцов в буфере и каналы, необходимые для звука.

[Карточка темы](../Темы/Asset_Management-Audio.md#p-28ee6a1d1256) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Buffers/audio_create_buffer_sound.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Buffers/audio_create_buffer_sound.htm)

## audio_create_play_queue

`audio_create_play_queue(queueformat, queuerate, queuechannels)` → `Real`

**Статус** — Pure=`false`.

Эта функция готовит буферную очередь для звука.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `queueformat` | `Constant.BufferDataType` | Обязательный | Формат буферных данных для использования (buffer_u8 или buffer_s16). |
| `queuerate` | `Real` | Обязательный | Скорость отбора данных в очереди буфера. |
| `queuechannels` | `Real` | Обязательный | Постоянная определённая линия. |

Подсказка имён компилятора — `audio_create_play_queue(bufferFormat, sampleRate, channels)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function prepares a buffer queue for audio.

`queueformat` — The format of the buffer data to use (buffer_u8 or buffer_s16).

`queuerate` — The sample rate of the data in the buffer queue.

`queuechannels` — A constant specifying the channels to use.

</details>

**Особенности применения**

- Заметьте, что вы должны освободить любые аудио очереди, созданные с этой функцией, когда это больше не требуется для предотвращения утечки памяти с помощью функции audio_free_play_queue().
- Эта функция будет приводить к созданию Audioplayback Asynchroon Eventions для каждого буфера в очереди, который заканчивается.

[Карточка темы](../Темы/Asset_Management-Audio.md#p-8898a20a45a4) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Buffers/audio_create_play_queue.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Buffers/audio_create_play_queue.htm)

## audio_create_stream

`audio_create_stream(filename)` → `Asset.GMSound`

**Статус** — Pure=`false`.

С помощью функции можно создать новый индекс звука, который затем может быть использован в обычных аудиофункциях для трансляции звука непосредственно из внешнего источника файла ОГГ.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `filename` | `String` | Обязательный | Файл (только OGG) для подачи звука. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can create a new sound index which can then be used in the regular audio functions to stream audio directly from an external OGG file source.

`filename` — The file (OGG only) to stream the audio from.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ После того, как вам больше не понадобится звук, вы должны назвать функцию audio_destroy_stream индексом звука, чтобы удалить ее из памяти, иначе вы можете получить утечку памяти. Это замедлит вашу игру и в конечном итоге разрушит ее.
- Функция требует прохождения к файлу (который может быть включенным файлом, например) и возвращает новый звук для использования.

[Карточка темы](../Темы/Asset_Management-Audio.md#p-96df4033db2a) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_create_stream.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_create_stream.htm)

## audio_create_sync_group

`audio_create_sync_group(loop)` → `Id.AudioSyncGroup`

**Статус** — Pure=`false`.

Эта функция создает синхронизированную группу и возвращает для нее уникальное идентификационное значение, которое затем должно использоваться во всех дополнительных аудиоссылках для этой группы.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `loop` | `Bool` | Обязательный | Следует ли вращаться по следам группы (верно) или нет (ложно). |

Подсказка имён компилятора — `audio_create_sync_group(looping)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function creates a sync group and returns a unique ID value for it which should then be used in all further audio function calls for this group.

`loop` — Whether the tracks in the group should loop (true) or not (false).

</details>

[Карточка темы](../Темы/Asset_Management-Audio.md#p-310b00ef3815) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Synchronisation/audio_create_sync_group.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Synchronisation/audio_create_sync_group.htm)

## audio_debug

`audio_debug(enable)` → `Undefined`

**Статус** — Pure=`false`.

Функция служит для отображения отладочной информации о аудиосистеме, при этом true включает ее и false выключает ее. С помощью этой функции будет отображаться звуковое окно Debug Overlay.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `enable` | `Bool` | Обязательный | Включить (включить до true) или отключить (false) отладку звука. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to display debug information about the audio system, with true switching it on and false to switch it off. Enabling this will display the Audio window of The Debug Overlay.

`enable` — Enable (set to true) or disable (false) audio debugging.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ для синхронизированных групп аудио, вы также имеете функцию audio_sync_group_debug.
- ПРИМЕЧАНИЕ Эта функция не работает на целевой платформе HTML5.

[Карточка темы](../Темы/Asset_Management-Audio.md#p-2a6ed859aa8c) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_debug.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_debug.htm)

## audio_destroy_stream

`audio_destroy_stream(sound)` → `Real`

**Статус** — Pure=`true`.

Эта функция уничтожает ранее созданный аудио поток из памяти. Любые дальнейшие звонки к звуку после его уничтожения будут давать ошибку.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `sound` | `Asset.GMSound` | Обязательный | Здоровый актив, возвращенный на audio_create_stream. |

Подсказка имён компилятора — `audio_destroy_stream(stream_sound_id)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function destroys a previously created audio stream from memory. Any further calls to the sound after it has been destroyed will give an error.

`sound` — The sound asset, as returned by audio_create_stream.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Это освободит поток, но на целевой платформе он может не появиться в менеджере памяти. Это потому, что GameMaker объединяет ресурсы памяти для предотвращения распределения памяти, и таким образом память останется выделенной до тех пор, пока она не понадобится для чего-то другого или повторно используется для нового потока.

[Карточка темы](../Темы/Asset_Management-Audio.md#p-8871ab469786) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_destroy_stream.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_destroy_stream.htm)

## audio_destroy_sync_group

`audio_destroy_sync_group(group_index)` → `Undefined`

**Статус** — Pure=`false`.

Аудиосинхронные группы должны быть уничтожены, когда они не используются для высвобождения памяти и звуковых ресурсов, связанных с ними, используя эту функцию.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `group_index` | `Id.AudioSyncGroup` | Обязательный | Групповой индекс, который должен быть уничтожен. |

Подсказка имён компилятора — `audio_destroy_sync_group(sync_group_id)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Audio sync groups need to be destroyed when not in use to free up the memory and sound resources associated with them using this function.

`group_index` — The group index to be destroyed.

</details>

[Карточка темы](../Темы/Asset_Management-Audio.md#p-9d92bb5a0718) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Synchronisation/audio_destroy_sync_group.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Synchronisation/audio_destroy_sync_group.htm)

## audio_effect_create

`audio_effect_create(type, [params])` → `Struct.AudioEffect`

**Статус** — Pure=`false`.

Эта функция создает и возвращает новый звуковой эффект struct, который может быть изменен для настройки свойств эффекта.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `type` | `Enum.AudioEffectType` | Обязательный | Тип звукового эффекта для создания. |
| `params` | `Struct` | Необязательный | A struct, содержащий любые первоначальные значения параметров воздействия. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function creates and returns a new audio effect struct, which can be modified to configure the effect's properties.

`type` — The type of audio effect to create.

`params` — A struct containing any initial values for the effect's parameters.

</details>

**Особенности применения**

- Список возможных аудиоэффектов, которые вы можете создать, см. AudioEfect Type Enum.
- Члены возвращенного struct зависят от типа звукового эффекта.

[Карточка темы](../Темы/Asset_Management-Audio.md#p-6cee5ba0de8d) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Effects/audio_effect_create.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Effects/audio_effect_create.htm)

## audio_emitter_bus

`audio_emitter_bus(emitter, bus)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция связывает эмиттер с аудиоавтобусом. Все звуки, которые проигрываются на этом эмиссии, обрабатываются аудиоавтобусом.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `emitter` | `Id.AudioEmitter` | Обязательный | Излучатель, который подключит к аудиоавтобусу. |
| `bus` | `Struct.AudioBus` | Обязательный | Звуковой автобус, чтобы связать эмиттер. |

Подсказка имён компилятора — `audio_emitter_bus(emitter_idx, bus)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function links an emitter to an audio bus. Any sounds played on this emitter will be processed by the audio bus.

`emitter` — The emitter to link to the audio bus.

`bus` — The audio bus to link the emitter to.

</details>

**Особенности применения**

- Это позволит отправить всю выходную мощность излучателя в данный автобус.
- Вы можете назначить любое число источников выбросов на автобус.

[Карточка темы](../Темы/Asset_Management-Audio.md#p-51819a3165ac) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Emitters/audio_emitter_bus.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Emitters/audio_emitter_bus.htm)

## audio_emitter_create

`audio_emitter_create()` → `Id.AudioEmitter`

**Статус** — Pure=`false`.

Эта функция создает новый аудиоизлучатель и возвращает индекс для него.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function creates a new audio emitter and returns the index for it.

</details>

**Особенности применения**

- Звуковой излучатель создан со следующими настройками по умолчанию:

[Карточка темы](../Темы/Asset_Management-Audio.md#p-fee1762e097c) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Emitters/audio_emitter_create.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Emitters/audio_emitter_create.htm)

## audio_emitter_exists

`audio_emitter_exists(index)` → `Bool`

**Статус** — Pure=`true`.

Эта функция возвращает, существует ли звукоизлучатель (верный) или нет (ложный).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Id.AudioEmitter` | Обязательный | Индекс эмиттера для проверки существования. |

Подсказка имён компилятора — `audio_emitter_exists(emitterid)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns whether an audio emitter exists (true) or not (false).

`index` — The index of the emitter to check the existence of.

</details>

[Карточка темы](../Темы/Asset_Management-Audio.md#p-991a195d2739) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Emitters/audio_emitter_exists.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Emitters/audio_emitter_exists.htm)

## audio_emitter_falloff

`audio_emitter_falloff(emitter, falloff_ref, falloff_max, falloff_factor)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно установить расстояние падения для эмиттера.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `emitter` | `Id.AudioEmitter` | Обязательный | Индекс излучателя должен меняться. |
| `falloff_ref` | `Real` | Обязательный | Контрольный параметр отклонения от слушателя (зажим). |
| `falloff_max` | `Real` | Обязательный | Максимальное расстояние падения по отношению к слушателю. |
| `falloff_factor` | `Real` | Обязательный | Коэффициент офсетного учета (невыполнение 1). |

Подсказка имён компилятора — `audio_emitter_falloff(emitterid, falloff_ref_dist,falloff_max_dist,falloff_factor)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can set the fall-off distance for an emitter.

`emitter` — The index of the emitter to change.

`falloff_ref` — The falloff reference relative to the listener (clamp).

`falloff_max` — The maximum falloff distance relative to the listener.

`falloff_factor` — The falloff factor (default 1).

</details>

**Особенности применения**

- То, как звук будет услышан, будет зависеть от исходного значения осадка (которое представляет собой расстояние, при котором объем для источника обычно падает наполовину) и коэффициента опускания (который влияет на звук, прошедший только за исходное расстояние офсетного осадка).
- Полное руководство по различным моделям выпадения и методам использования этих значений см. функцию audio_falloff_set_model().

[Карточка темы](../Темы/Asset_Management-Audio.md#p-ef2a663e7abc) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Emitters/audio_emitter_falloff.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Emitters/audio_emitter_falloff.htm)

## audio_emitter_free

`audio_emitter_free(emitter)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно удалить данный эмиттер из памяти.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `emitter` | `Id.AudioEmitter` | Обязательный | Индекс свободного выброса. |

Подсказка имён компилятора — `audio_emitter_free(emitterid)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can remove the given emitter from memory.

`emitter` — The index of the emitter to free.

</details>

**Особенности применения**

- Эта функция инициирует Audio Playbackd Async Action для каждого случая звукового объекта, на который она влияет.
- Звуковой объект, который сейчас играет на эмиттере, сдерживается силой.

[Карточка темы](../Темы/Asset_Management-Audio.md#p-acdff3b534c3) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Emitters/audio_emitter_free.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Emitters/audio_emitter_free.htm)

## audio_emitter_gain

`audio_emitter_gain(emitter, gain, [time])` → `Undefined`

**Статус** — Pure=`false`.

Эта функция устанавливает максимальную прибыль (объем) звука.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `emitter` | `Id.AudioEmitter` | Обязательный | Индекс излучателя должен меняться. |
| `gain` | `Real` | Обязательный | Максимальная прибыль (невыполнение 1). |
| `time` | `Real` | Необязательный | Длина изменения прибыли в миллисекундах. |

Подсказка имён компилятора — `audio_emitter_gain(emitterid,gain,[time])`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function sets the maximum gain (volume) for the sound.

`emitter` — The index of the emitter to change.

`gain` — The maximum gain (default 1).

`time` — The length for the change in gain in milliseconds.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Окончательный том будет также зависеть от глобальной аудиопозиции, установленной функцией audio_master_gain.
- Звуковые устройства и/или операционные системы иногда могут пытаться изменить амплитуду звука, чтобы защитить пользователя от звуков, которые в противном случае были бы очень громкими, например, путем нормализации звукового потока или выреза амплитуды до 1. Как это удаётся сделать, является специфичной для аудиоприбора или ОС, который обрабатывает звук вашей игры.
- Взятый объем звука может измениться в зависимости от офсетного значения и положения, которое он имеет по отношению к слушателю, но, установив выигрыш с этой функцией, полный объем никогда не превысит указанного объёма.
- Эта функция изменит объем звука, пока он будет воспроизведен, а также все последующие звуки, проигрываемые через данный эмиттер.

[Карточка темы](../Темы/Asset_Management-Audio.md#p-e4d3ff7c7886) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Emitters/audio_emitter_gain.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Emitters/audio_emitter_gain.htm)

## audio_emitter_get_bus

`audio_emitter_get_bus(emitter)` → `Struct.AudioBus`

**Статус** — Pure=`true`.

Эта функция возвращает аудиоавтобус, с которым связан эмиттер.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `emitter` | `Id.AudioEmitter` | Обязательный | Излучатель, звуковой автобус которого должен быть возвращен. |

Подсказка имён компилятора — `audio_emitter_get_bus(emitter_idx)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the audio bus that an emitter is linked to.

`emitter` — The emitter whose audio bus should be returned.

</details>

**Особенности применения**

- По умолчанию звукоизлучатели подключены к основному аудиоавтобусу, доступ к которому открыт до audio_bus_main года.

[Карточка темы](../Темы/Asset_Management-Audio.md#p-e5a46bdb1c1e) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Emitters/audio_emitter_get_bus.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Emitters/audio_emitter_get_bus.htm)

## audio_emitter_get_gain

`audio_emitter_get_gain(emitter)` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает текущий выигрыш (объем), установленный для данного звукового излучателя, обычно между 0 и 1, где 0 является молчаливым и 1 - полным объемом.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `emitter` | `Id.AudioEmitter` | Обязательный | Индекс используемого эмиттера. |

Подсказка имён компилятора — `audio_emitter_get_gain(emitterid)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the current gain (volume) set for the given audio emitter, normally between 0 and 1, where 0 is silent and 1 is full volume.

`emitter` — The index of the emitter to use.

</details>

[Карточка темы](../Темы/Asset_Management-Audio.md#p-e00208e5babb) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Emitters/audio_emitter_get_gain.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Emitters/audio_emitter_get_gain.htm)

## audio_emitter_get_listener_mask

`audio_emitter_get_listener_mask(emitterid)` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает бит-маскированные данные, которые определяют, из каких звуков должен избираться из излучатель.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `emitterid` | `Id.AudioEmitter` | Обязательный | Единственный идентификатор эмиттера, чтобы получить маску |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will return the bit-mask data that defines which audio listeners an emitter should play sounds from.

`emitterid` — The unique ID of the emitter to get the mask of

</details>

[Карточка темы](../Темы/Asset_Management-Audio.md#p-7284ee7fb6bd) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Emitters/audio_emitter_get_listener_mask.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Emitters/audio_emitter_get_listener_mask.htm)

## audio_emitter_get_pitch

`audio_emitter_get_pitch(emitter)` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает текущее значение, установленное для данного звукового излучателя.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `emitter` | `Id.AudioEmitter` | Обязательный | Индекс используемого эмиттера. |

Подсказка имён компилятора — `audio_emitter_get_pitch(emitterid)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the current pitch value set for the given audio emitter.

`emitter` — The index of the emitter to use.

</details>

[Карточка темы](../Темы/Asset_Management-Audio.md#p-e83607868229) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Emitters/audio_emitter_get_pitch.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Emitters/audio_emitter_get_pitch.htm)

## audio_emitter_get_vx

`audio_emitter_get_vx(emitter)` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает текущую скорость по оси x для данного звукового излучателя.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `emitter` | `Id.AudioEmitter` | Обязательный | Индекс используемого эмиттера. |

Подсказка имён компилятора — `audio_emitter_get_vx(emitterid)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the current velocity along the x axis for the given audio emitter.

`emitter` — The index of the emitter to use.

</details>

[Карточка темы](../Темы/Asset_Management-Audio.md#p-b3e99c96f839) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Emitters/audio_emitter_get_vx.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Emitters/audio_emitter_get_vx.htm)

## audio_emitter_get_vy

`audio_emitter_get_vy(emitter)` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает текущую скорость по оси y для данного звукового излучателя.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `emitter` | `Id.AudioEmitter` | Обязательный | Индекс используемого эмиттера. |

Подсказка имён компилятора — `audio_emitter_get_vy(emitterid)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the current velocity along the y axis for the given audio emitter.

`emitter` — The index of the emitter to use.

</details>

[Карточка темы](../Темы/Asset_Management-Audio.md#p-1d0db0d99d1f) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Emitters/audio_emitter_get_vy.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Emitters/audio_emitter_get_vy.htm)

## audio_emitter_get_vz

`audio_emitter_get_vz(emitter)` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает текущую скорость по оси z для данного звукового излучателя.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `emitter` | `Id.AudioEmitter` | Обязательный | Индекс используемого эмиттера. |

Подсказка имён компилятора — `audio_emitter_get_vz(emitterid)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the current velocity along the z axis for the given audio emitter.

`emitter` — The index of the emitter to use.

</details>

[Карточка темы](../Темы/Asset_Management-Audio.md#p-662eabdd054b) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Emitters/audio_emitter_get_vz.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Emitters/audio_emitter_get_vz.htm)

## audio_emitter_get_x

`audio_emitter_get_x(emitter)` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает текущее положение x данного звукового излучателя.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `emitter` | `Id.AudioEmitter` | Обязательный | Индекс используемого эмиттера. |

Подсказка имён компилятора — `audio_emitter_get_x(emitterid)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the current x position of the given audio emitter.

`emitter` — The index of the emitter to use.

</details>

[Карточка темы](../Темы/Asset_Management-Audio.md#p-cc500e8cfcc6) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Emitters/audio_emitter_get_x.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Emitters/audio_emitter_get_x.htm)

## audio_emitter_get_y

`audio_emitter_get_y(emitter)` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает текущее положение y данного звукового излучателя.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `emitter` | `Id.AudioEmitter` | Обязательный | Индекс используемого эмиттера. |

Подсказка имён компилятора — `audio_emitter_get_y(emitterid)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the current y position of the given audio emitter.

`emitter` — The index of the emitter to use.

</details>

[Карточка темы](../Темы/Asset_Management-Audio.md#p-99fa3d66b74f) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Emitters/audio_emitter_get_y.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Emitters/audio_emitter_get_y.htm)

## audio_emitter_get_z

`audio_emitter_get_z(emitter)` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает текущее положение z данного звукового излучателя.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `emitter` | `Id.AudioEmitter` | Обязательный | Индекс используемого эмиттера. |

Подсказка имён компилятора — `audio_emitter_get_z(emitterid)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the current z position of the given audio emitter.

`emitter` — The index of the emitter to use.

</details>

[Карточка темы](../Темы/Asset_Management-Audio.md#p-b7ad9847028a) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Emitters/audio_emitter_get_z.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Emitters/audio_emitter_get_z.htm)

## audio_emitter_pitch

`audio_emitter_pitch(emitter, pitch)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция может использоваться для изменения величины всех звуков, излучаемых данным эмиссионным устройством. Это множитель, так как входное значение умножает текущую величину на это количество, поэтому значение по умолчанию 1 не меняется, а значение менее 1 снижает мощность и больше 1 повышает величину.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `emitter` | `Id.AudioEmitter` | Обязательный | Индекс излучателя должен меняться. |
| `pitch` | `Real` | Обязательный | Множитель полей (по умолчанию 1). |

Подсказка имён компилятора — `audio_emitter_pitch(emitterid,pitch)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to change the pitch of all sounds emitted from the given emitter. It is a pitch multiplier, in that the input value multiplies the current pitch by that amount, so the default value of 1 is no pitch change, while a value of less than 1 will lower the pitch and greater than 1 will raise the pitch.

`emitter` — The index of the emitter to change.

`pitch` — The pitch multiplier (default 1).

</details>

**Особенности применения**

- Для того чтобы изменение в позе было слышно, звуки, уже проигрывающие на звукоизлучателе, не обязательно должны возобновляться. Изменение в постановке производится немедленно.
- Вводное значение умножает текущую величину на эту величину, поэтому значение 1 не меняется, а значение менее 1 снижает мощность и больше 1 повышает величину.

[Карточка темы](../Темы/Asset_Management-Audio.md#p-b7d8be82d5bf) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Emitters/audio_emitter_pitch.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Emitters/audio_emitter_pitch.htm)

## audio_emitter_position

`audio_emitter_position(emitter, x, y, z)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно изменить положение звукового излучателя в 3D аудиопространства. Это положение будет влиять на звук различными способами в зависимости от того, где слушатель расположен также в аудиопространстве (по умолчанию находится (0, 0, 0)).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `emitter` | `Id.AudioEmitter` | Обязательный | Индекс излучателя должен меняться. |
| `x` | `Real` | Обязательный | Положение x. |
| `y` | `Real` | Обязательный | У. |
| `z` | `Real` | Обязательный | Положение z. |

Подсказка имён компилятора — `audio_emitter_position(emitterid,x,y,z)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can change the position of an audio emitter within the 3D audio space. The position will affect the sound in different ways depending on where the listener is positioned within the audio space too (the default position is (0, 0, 0)).

`emitter` — The index of the emitter to change.

`x` — The x position.

`y` — The y position.

`z` — The z position.

</details>

[Карточка темы](../Темы/Asset_Management-Audio.md#p-6af449e50cfc) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Emitters/audio_emitter_position.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Emitters/audio_emitter_position.htm)

## audio_emitter_set_listener_mask

`audio_emitter_set_listener_mask(emitterid, mask)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция может использоваться для установки бит-маски для эмиттера, чтобы все звуки, проигрываемые через излучатель, играли только от тех слушателей, которые указаны.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `emitterid` | `Id.AudioEmitter` | Обязательный | Единственный идентификатор эмиттера, который устанавливает маску |
| `mask` | `Real` | Обязательный | Данные с битмаской для звука |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to set the the bit-mask for an emitter so that all sounds played through the emitter will play only from those listeners specified.

`emitterid` — The unique ID of the emitter to set the mask of

`mask` — The bitmask data to set for the sound

</details>

[Карточка темы](../Темы/Asset_Management-Audio.md#p-b72c12eaae46) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Emitters/audio_emitter_set_listener_mask.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Emitters/audio_emitter_set_listener_mask.htm)

## audio_emitter_velocity

`audio_emitter_velocity(emitter, vx, vy, vz)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция может использоваться для получения эффекта доплера и моделирования звукового движения на основе вектора, который определяется по данному относительному положению x, y и z.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `emitter` | `Id.AudioEmitter` | Обязательный | Индекс излучателя должен меняться. |
| `vx` | `Real` | Обязательный | Значение x вектора (по умолчанию 0). |
| `vy` | `Real` | Обязательный | Значение y вектора (по умолчанию 0). |
| `vz` | `Real` | Обязательный | Значение z-вектора (по умолчанию 0). |

Подсказка имён компилятора — `audio_emitter_velocity(emitterid,vx,vy,vz)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to give an emitter Doppler effects and simulate audio motion based on the vector that is resolved from the given relative x, y and z positions.

`emitter` — The index of the emitter to change.

`vx` — The x vector value (default 0).

`vy` — The y vector value (default 0).

`vz` — The z vector value (default 0).

</details>

[Карточка темы](../Темы/Asset_Management-Audio.md#p-1dae2f6e9226) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Emitters/audio_emitter_velocity.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Emitters/audio_emitter_velocity.htm)

## audio_exists

`audio_exists(index)` → `Bool`

**Статус** — Pure=`true`.

Эта функция возвращает, существует ли Звуковой актив. Звук для проверки может быть либо единым объектным примером звука (индекс отдельных воспроизведенных звуков может храниться в переменной при использовании audio_play_sound или audio_play_sound_at функций), либо звуковым активом.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Asset.GMSound,Id.Sound` | Обязательный | Индекс звука для проверки существования. |

Подсказка имён компилятора — `audio_exists(soundid)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns whether a Sound Asset exists. The sound to check can either be a single instance of a sound (the index for individual sounds being played can be stored in a variable when using the audio_play_sound or audio_play_sound_at functions) or a sound asset.

`index` — The index of the sound to check the existence of.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ, если указатель, который вы ищете, не был инициализирован ранее, эта функция будет вызывать ошибку, поскольку она ищет несуществующие индексы активов.

[Карточка темы](../Темы/Asset_Management-Audio.md#p-73980cb415b7) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_exists.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_exists.htm)

## audio_falloff_set_model

`audio_falloff_set_model(model)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция устанавливает аудиомодель, используемую в вашей игре.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `model` | `Constant.AudioFalloff` | Обязательный | Константа, использованная для установки модели осадки. |

Подсказка имён компилятора — `audio_falloff_set_model(falloffmode)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function sets the audio falloff model used in your game.

`model` — The constant used to set the falloff model.

</details>

**Особенности применения**

- Чтобы добавить больше универсальности в аудиодвигатель, GameMaker позволяет вам выбрать модель офсета, которая подходит для вашей игры.
- Модель выпадения по умолчанию audio_falloff_none, что означает, что при использовании излучателей или настроенного звука не будет осадки, если только вы не измените модель выпадения.
- Когда вы проигрываете звук через audio_play_sound_at() или настраиваете осадку для эмиттера, есть три аргумента, которые вам нужно поставить, и каждый из них подходит для конкретной модели и повлияет на то, как конечный звук будет услышан игроком в зависимости от расстояния, которое слушатель находится от источника.

[Карточка темы](../Темы/Asset_Management-Audio.md#p-74c131ed3e3e) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_falloff_set_model.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_falloff_set_model.htm)

## audio_free_buffer_sound

`audio_free_buffer_sound(index)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно освободить значение указателя, связанное с идентификатором звука.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Real|Asset.GMSound` | Обязательный | Индекс буферного звука свободен. |

Подсказка имён компилятора — `audio_free_buffer_sound( soundId )`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can free up the pointer index value associated with the sound ID.

`index` — The index of the buffered sound to free.

</details>

[Карточка темы](../Темы/Asset_Management-Audio.md#p-7df16ca16ed4) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Buffers/audio_free_buffer_sound.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Buffers/audio_free_buffer_sound.htm)

## audio_free_play_queue

`audio_free_play_queue(queueindex)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция используется для высвобождения памяти, связанной с данной звуковой очередью.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `queueindex` | `Real` | Обязательный | Индекс очереди на свободу. |

Подсказка имён компилятора — `audio_free_play_queue(queueId)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function is used to free up the memory associated with the given audio queue.

`queueindex` — The index of the queue to free.

</details>

**Особенности применения**

- Эта функция запустит Audioplayback Asynchroon Action, и в этом случае в переменной async_load будет создана специальная карта DS со следующими парами ключей/значений:

[Карточка темы](../Темы/Asset_Management-Audio.md#p-70a092499e6c) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Buffers/audio_free_play_queue.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Buffers/audio_free_play_queue.htm)

## audio_get_listener_count

`audio_get_listener_count()` → `Real`

**Статус** — Pure=`true`.

Некоторые целевые платформы позволяют слушать несколько человек, поэтому важно знать, сколько их будет до изменения или использования различных слушателей. Эта функция повторит количество слушателей.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Certain target platforms permit more than one listener, so it is important that you know how many the target has before changing or using different listeners. This function will return the number of listeners available.

</details>

[Карточка темы](../Темы/Asset_Management-Audio.md#p-6880d1b4b59c) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Listeners/audio_get_listener_count.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Listeners/audio_get_listener_count.htm)

## audio_get_listener_info

`audio_get_listener_info(num)` → `Id.DsMap`

**Статус** — Pure=`true`.

Эта функция создаст карту DS и наполнит ее информацией для данного слушателя.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `num` | `Real` | Обязательный | Номер слушателя, чтобы получить данные. |

Подсказка имён компилятора — `audio_get_listener_info(index)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will create a DS map and populate it with information for the given listener.

`num` — The listener number to get the data for.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ: Вы отвечаете за уничтожение возвращенной карты DS с использованием соответствующей функции.
- Карта DS будет содержать следующие ключи:
- Значение маски может быть использовано для установки звука или излучателя, чтобы одновременно играть от нескольких слушателей, просто используя биту или "PP" для создания маски звука (см. пример кода ниже), в то время как индекс используется для определения свойств, таких как положение или скорость для данного слушателя, с использованием функций типа audio_listener_set_position().

[Карточка темы](../Темы/Asset_Management-Audio.md#p-033b5aaf216f) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Listeners/audio_get_listener_info.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Listeners/audio_get_listener_info.htm)

## audio_get_listener_mask

`audio_get_listener_mask()` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает данные бит-маски, которые определяют текущую по умолчанию (глобальную) маску для аудиослушателей.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will return the bit-mask data that defines the current default (global) mask for the audio listeners.

</details>

[Карточка темы](../Темы/Asset_Management-Audio.md#p-11b07845e4c3) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Listeners/audio_get_listener_mask.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Listeners/audio_get_listener_mask.htm)

## audio_get_master_gain

`audio_get_master_gain(listenerindex)` → `Real`

**Статус** — Pure=`true`.

С помощью функции можно получить абсолютное значение для глобального объема всех звуков и музыки для конкретного слушателя.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `listenerindex` | `Real,Id.AudioListener` | Обязательный | Индекс слушателя, чтобы получить прибыль. |

Подсказка имён компилятора — `audio_get_master_gain(listenerIndex)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can get the absolute value for the global volume of all sounds and music for a specific listener.

`listenerindex` — The index of the listener to get the gain of.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ на некоторых платформах вы можете получить прибыль более 1, хотя значение 1 считается "полным объемом", и что-либо большее может ввести аудиорезюмирование.
- Используйте db_to_lin и lin_to_db для перерасчета между линейными прибылью и выгодами, выраженными в децибелах (dB).
- Индекс слушателя по умолчанию равен 0, но вы можете использовать функцию audio_get_listener_info для получения различных индексов, доступных для целевой платформы.

[Карточка темы](../Темы/Asset_Management-Audio.md#p-c0f2f1192e51) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_get_master_gain.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_get_master_gain.htm)

## audio_get_name

`audio_get_name(index)` → `String`

**Статус** — Pure=`true`.

Эта функция возвращает имя данного аудио актива как строки.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Id.Sound,Asset.GMSound` | Обязательный | Указатель звука, который нужно проверить. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will return the name of a given audio asset as a string.

`index` — The index of the sound to check.

</details>

**Особенности применения**

- Примечание: Приведенная строка не является идентичной идентификации ресурсов и не может использоваться для доступа к самому ресурсу, поэтому ее следует использовать только для демонстрации или проверки ошибок.
- Значение "индекс" может быть значением самого актива (как показано в Sound объекте Asset Browser) или идентификатором, который дается, когда вы играете звук, используя, например, audio_play_sound.
- Для получения фактической ссылки на актив, которая первоначально использовалась для воспроизведения звукового примера объекта, используйте audio_sound_get_asset.

[Карточка темы](../Темы/Asset_Management-Audio.md#p-fea80203c7f0) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_get_name.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_get_name.htm)

## audio_get_recorder_count

`audio_get_recorder_count()` → `Real`

**Статус** — Pure=`true`.

Эта функция повторит количество аудиозаписывающих источников (таких, как микрофоны и т.д.), доступных для вашей игры.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will return the number of audio recording sources (like microphones, etc.) currently available to your game.

</details>

**Особенности применения**

- Эта функция всегда будет возвращать 1 на GX.games и iOS/tvOS целевые показатели.

[Карточка темы](../Темы/Asset_Management-Audio.md#p-1e0c06accce6) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Buffers/audio_get_recorder_count.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Buffers/audio_get_recorder_count.htm)

## audio_get_recorder_info

`audio_get_recorder_info(recorder_index)` → `Real`

**Статус** — Pure=`true`.

Эта функция позволит вернуть ДС Карту с информацией о данном исходном индексе регистратора.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `recorder_index` | `Real` | Обязательный | Индекс источника записи для получения информации. |

Подсказка имён компилятора — `audio_get_recorder_info(recorder_num)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will return a DS Map with information about the given recorder source index.

`recorder_index` — The index of the recorder source to get the information from.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Большинство платформ поддерживают звукозапись в той или иной форме, но это не означает, что все устройства будут разрешать ее, даже если платформа это сделает, так что вы должны всегда проверять, чтобы функция audio_get_recorder_count() возвращала значение больше 0 для проверки наличия записывающих устройств до использования остальных функций записи.
- Обратите внимание, что, хотя функция создает для вас карту DS, она не удаляет ее позже и поэтому вы должны уничтожить карту сами, когда она больше не нужна для предотвращения утечки памяти.

[Карточка темы](../Темы/Asset_Management-Audio.md#p-eae308429cd3) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Buffers/audio_get_recorder_info.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Buffers/audio_get_recorder_info.htm)

## audio_get_type

`audio_get_type(index)` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает тип данного звукового актива, который может быть либо показан по потоку (1), либо в памяти (0).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Id.Sound,Asset.GMSound` | Обязательный | Указатель звука, который нужно проверить. |

Подсказка имён компилятора — `audio_get_type(soundid)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the type of the given sound asset, which can be either streamed (1) or in memory (0).

`index` — The index of the sound to check.

</details>

**Особенности применения**

- Если вам нужно знать, является ли данный звук для потокового звука, вы можете использовать эту функцию, что приведет к смертельной ошибке, если индекс не указывает на правильный звук.

[Карточка темы](../Темы/Asset_Management-Audio.md#p-a65663c325c3) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_get_type.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_get_type.htm)

## audio_group_get_assets

`audio_group_get_assets(group_index)` → `Array[Asset.GMSound]`

**Статус** — Pure=`true`.

Эта функция будет возвращать массив, содержащий индекс активов каждого аудио актива в данной аудиогруппе.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `group_index` | `Asset.GMAudioGroup` | Обязательный | Индекс аудиогруппы, индексы активов которой должны быть извлечены. |

Подсказка имён компилятора — `audio_group_get_assets(groupId)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will return an array containing the asset index of each audio asset in the given audio group.

`group_index` — The index of the audio group whose asset indices should be retrieved.

</details>

**Особенности применения**

- В вышеуказанном коде массив, содержащий все идентификаторы активов в по умолчанию аудиогруппы audiogroup_default, возвращается звонком на audio_group_get_assets и хранится во временных переменных _активах.

[Карточка темы](../Темы/Asset_Management-Audio.md#p-4f905dd0cf6c) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Groups/audio_group_get_assets.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Groups/audio_group_get_assets.htm)

## audio_group_get_gain

`audio_group_get_gain(groupid)` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает групповой выигрыш данной аудиогруппы.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `groupid` | `Asset.GMAudioGroup` | Обязательный | Индекс аудиогруппы для проверки (определяемый в окне Audio Group) |

Подсказка имён компилятора — `audio_group_get_gain(groupId)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will return the group gain of a given audio group.

`groupid` — The index of the audio group to check (as defined in the Audio Groups window)

</details>

**Особенности применения**

- Это получает прибыль от группы звука по умолчанию и хранит ее в переменной.

[Карточка темы](../Темы/Asset_Management-Audio.md#p-c2b89c3ac782) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Groups/audio_group_get_gain.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Groups/audio_group_get_gain.htm)

## audio_group_is_loaded

`audio_group_is_loaded(groupid)` → `Bool`

**Статус** — Pure=`true`.

Эта функция будет проверять конкретную аудиогруппу, чтобы проверить, загружена ли она в память, готова ли к использованию.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `groupid` | `Asset.GMAudioGroup` | Обязательный | Индекс аудиогруппы для проверки (определяемый в окне Audio Group) |

Подсказка имён компилятора — `audio_group_is_loaded( groupId )`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will check a specific audio group to see if it has been loaded into memory, ready for use.

`groupid` — The index of the audio group to check (as defined in the Audio Groups Window)

</details>

[Карточка темы](../Темы/Asset_Management-Audio.md#p-8ff0740bb2cb) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Groups/audio_group_is_loaded.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Groups/audio_group_is_loaded.htm)

## audio_group_load

`audio_group_load(groupid)` → `Bool`

**Статус** — Pure=`false`.

Эта функция загрузит все звуки, которые обозначены как принадлежащие данной аудиогруппе, в память.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `groupid` | `Asset.GMAudioGroup` | Обязательный | Индекс группы звука для загрузки (определяемый в окне Audio Group) |

Подсказка имён компилятора — `audio_group_load( groupId )`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will load all the sounds that are flagged as belonging to the given Audio Group into memory.

`groupid` — The index of the audio group to load (as defined in the Audio Groups Window)

</details>

**Особенности применения**

- Примечание Функция асинхронная, так что ваша игра будет продолжаться, пока звук загружен на фоне. Это означает, что она также вызовет асинхронное событие нагрузки/сохранения, чтобы сообщить вам, что вся группа была загружена в память и что звуки могут быть использованы.
- Функция возвращает true, если начинается погрузка, и false, если идентификационный номер группы недействителен или если он уже указан для погрузки.

[Карточка темы](../Темы/Asset_Management-Audio.md#p-4557d38a10cb) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Groups/audio_group_load.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Groups/audio_group_load.htm)

## audio_group_load_progress

`audio_group_load_progress(groupid)` → `Real`

**Статус** — Pure=`true`.

Эта функция будет проверять ход загрузки для аудиогруппы и возвращать (ближайшее) значение в диапазоне 0 - 100.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `groupid` | `Asset.GMAudioGroup` | Обязательный | Индекс аудиогруппы для проверки (определяемый в окне Audio Group) |

Подсказка имён компилятора — `audio_group_load_progress( groupId )`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will check the loading progress for an audio group and return an (approximate) value between 0 and 100.

`groupid` — The index of the audio group to check (as defined in the Audio Groups Window)

</details>

[Карточка темы](../Темы/Asset_Management-Audio.md#p-24fa68f572ec) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Groups/audio_group_load_progress.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Groups/audio_group_load_progress.htm)

## audio_group_name

`audio_group_name(groupid)` → `String`

**Статус** — Pure=`true`.

Эта функция возвращает строку, содержащую название данной аудиогруппы для показа или проверки.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `groupid` | `Asset.GMAudioGroup` | Обязательный | Значение индекса постоянной для проверки аудиогруппы (определено в окне Audio Group) |

Подсказка имён компилятора — `audio_group_name( groupId )`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will return a string containing the name of the given audio group for displaying or checking.

`groupid` — The index value constant of the audio group to check (as defined in the Audio Groups Window)

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ По умолчанию аудиогруппа audiogroup_default.
- Когда вы определяете аудиогруппу в окне Audio Group, вы даете ей уникальное имя, которое GameMaker превращается в константу для использования в качестве ID-значения группы.

[Карточка темы](../Темы/Asset_Management-Audio.md#p-2aea0cdb84cf) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Groups/audio_group_name.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Groups/audio_group_name.htm)

## audio_group_set_gain

`audio_group_set_gain(groupid, volume, [time])` → `Undefined`

**Статус** — Pure=`false`.

С этой функцией можно упустить группу звуков в течение определенного периода времени или выпустить их, или использовать для мгновенного нарастания группы. Время измеряется в миллисекундах, и функция требует, чтобы вы ввели окончательный уровень прибыли для группы, который должен быть достигнут к концу этого времени. Это увеличение может быть между 0 (тихонько) и 1 (полный объем), а шкала линейна.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `groupid` | `Asset.GMAudioGroup` | Обязательный | Индекс звуковой группы, который должен быть установлен (как определено в окне Audio Group) |
| `volume` | `Real` | Обязательный | Окончательное значение для группового объема. |
| `time` | `Real` | Необязательный | Длина изменения прибыли в миллисекундах. |

Подсказка имён компилятора — `audio_group_set_gain( groupId, volume, [time] )`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can fade a group of sounds in or out over a given length of time, or it can be used to set the group gain instantly. The time is measured in milliseconds, and the function requires that you input a final level of gain for the group to have reached by the end of that time. This gain can be between 0 (silent) and 1 (full volume) and the scale is linear.

`groupid` — The index of the audio group to stop (as defined in the Audio Groups Window)

`volume` — The final value for the group volume.

`time` — The length of the change in gain in milliseconds.

</details>

**Особенности применения**

- Звуковые устройства и/или операционные системы иногда могут пытаться изменить амплитуду звука, чтобы защитить пользователя от звуков, которые в противном случае были бы очень громкими, например, путем нормализации звукового потока или выреза амплитуды до 1. Как это удаётся сделать, является специфичной для аудиоприбора или ОС, который обрабатывает звук вашей игры.

[Карточка темы](../Темы/Asset_Management-Audio.md#p-ce83d7c8a7bb) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Groups/audio_group_set_gain.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Groups/audio_group_set_gain.htm)

## audio_group_stop_all

`audio_group_stop_all(groupid)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция остановит все звуки от данной аудиогруппы, которая в настоящее время играет.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `groupid` | `Asset.GMAudioGroup` | Обязательный | Индекс звуковой группы, который должен быть установлен (как определено в окне Audio Group) |

Подсказка имён компилятора — `audio_group_stop_all( groupId )`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will stop all sounds from the given audio group that are currently playing.

`groupid` — The index of the audio group to stop (as defined in the Audio Groups Window)

</details>

[Карточка темы](../Темы/Asset_Management-Audio.md#p-c037fc47ddb5) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Groups/audio_group_stop_all.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Groups/audio_group_stop_all.htm)

## audio_group_unload

`audio_group_unload(groupid)` → `Bool`

**Статус** — Pure=`false`.

Эта функция разгрузит все звуки, которые обозначены как относящиеся к данной Audio Group, в память. Обратите внимание, что любой звук, который сейчас проигрывается, когда эта функция называется, будет остановлен.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `groupid` | `Asset.GMAudioGroup` | Обязательный | Индекс аудиогруппы для разгрузки (определяемый в окне Audio Group) |

Подсказка имён компилятора — `audio_group_unload( groupId )`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will unload all the sounds that are flagged as belonging to the given Audio Group into memory. Note that any audio currently being played when this function is called will be stopped.

`groupid` — The index of the audio group to unload (as defined in the Audio Groups Window)

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Любой звук, который в настоящее время проигрывается при названии этой функции, будет остановлен.
- Функция возвратит true, если начинается разгрузка, и false, если идентификационный номер группы недействителен или если он уже указан для разгрузки.

[Карточка темы](../Темы/Asset_Management-Audio.md#p-266877087368) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Groups/audio_group_unload.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Groups/audio_group_unload.htm)

## audio_is_paused

`audio_is_paused(index)` → `Bool`

**Статус** — Pure=`true`.

Эта функция проверяет данный звук, чтобы убедиться, что он в настоящее время приостановлен.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Id.Sound,Asset.GMSound` | Обязательный | Указатель звука, который нужно проверить. |

Подсказка имён компилятора — `audio_is_paused(soundid)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will check the given sound to see if it is currently paused.

`index` — The index of the sound to check.

</details>

**Особенности применения**

- Звук может быть либо единым объектом звука (индекс отдельных воспроизведенных звуков может храниться в переменной при использовании функций audio_play_sound() или audio_play_sound_at()), либо звуковым активом, и в этом случае будут проверяться все случайные примеры данного звука, и если любой из них будет приостановлен, функция возвратит true в противном случае она возвратит false.

[Карточка темы](../Темы/Asset_Management-Audio.md#p-2b896969dd85) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_is_paused.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_is_paused.htm)

## audio_is_playing

`audio_is_playing(index)` → `Bool`

**Статус** — Pure=`true`.

Эта функция проверяет данный звук, чтобы проверить, работает ли он в настоящее время.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Id.Sound,Asset.GMSound` | Обязательный | Указатель звука, который нужно проверить. |

Подсказка имён компилятора — `audio_is_playing(soundid)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will check the given sound to see if it is currently playing.

`index` — The index of the sound to check.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Эта функция будет по-прежнему возвращаться true, если ранее проверяемый звук был приостановлен с использованием функции audio_pause_sound.
- Звук может быть либо единственным примером звука (индекс отдельных воспроизведенных звуков может храниться в переменной при использовании аудио_play_sound, Audio_play_Sound_at, Audio_play_Sound_on и Audio_play_Sound_ext функций), либо звуковым активом, в этом случае все примеры данного звука будут проверены и если кто-либо из них будет играть функцию, то в противном случае он возвратит ложную информацию.

[Карточка темы](../Темы/Asset_Management-Audio.md#p-f56fe1b70733) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_is_playing.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_is_playing.htm)

## audio_listener_get_data

`audio_listener_get_data(index)` → `Id.DsMap`

**Статус** — Pure=`true`.

Эта функция создаст карту DS и наполнит ее значениями местоположения, скорости и ориентации для данного слушателя. Индекс слушателя по умолчанию равен 0, но вы можете использовать функцию audio_get_listener_info() для получения различных индексов, имеющихся для целевой платформы. Если вы предлагаете неправильный индекс слушателя, то функция вернется -1.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Real` | Обязательный | Слушатель получает данные (по умолчанию 0). |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will create a DS map and populate it with the position, velocity and orientation values for the given listener. The default listener index is 0, but you can use the function audio_get_listener_info() to get the different indices available for the target platform. If you provide an incorrect listener index then the function will return -1.

`index` — The listener to get the data for (default 0).

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ: Вы отвечаете за уничтожение возвращенной карты DS с использованием соответствующей функции.
- Карта DS будет содержать следующие ключи:

[Карточка темы](../Темы/Asset_Management-Audio.md#p-36e2d44e6def) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Listeners/audio_listener_get_data.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Listeners/audio_listener_get_data.htm)

## audio_listener_orientation

`audio_listener_orientation(lookat_x, lookat_y, lookat_z, up_x, up_y, up_z)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно изменить ориентацию слушателя в 3D аудиопространстве. Взгляд на направление и вверх основан на векторах, которые вытекают из данного относительного положения x, y и z, и по умолчанию на (0, 0, 1000) для вида в направлении и (0, 1, 0) для направления вверх.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `lookat_x` | `Real` | Обязательный | Вектор х (по умолчанию 0). |
| `lookat_y` | `Real` | Обязательный | Вектор y (по умолчанию 0). |
| `lookat_z` | `Real` | Обязательный | Вектор z (по умолчанию 1000). |
| `up_x` | `Real` | Обязательный | Вектор x вверх (по умолчанию 0). |
| `up_y` | `Real` | Обязательный | Вектор y вверх (по умолчанию 1). |
| `up_z` | `Real` | Обязательный | Вектор z вверх (по умолчанию 0). |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can change the orientation of the listener within the 3D audio space. The look at direction and up direction are based on the vectors that are resolved from the given relative x, y and z positions, and default to (0, 0, 1000) for the look at direction and (0, 1, 0) for the up direction.

`lookat_x` — The x look vector (default 0).

`lookat_y` — The y look vector (default 0).

`lookat_z` — The z look vector (default 1000).

`up_x` — The x up vector (default 0).

`up_y` — The y up vector (default 1).

`up_z` — The z up vector (default 0).

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ, если у вас есть несколько слушателей, вы должны использовать функцию audio_listener_set_orientation().
- Изменение ориентации слушателя с этой функцией изменит то, как звук, созданный аудиоизлучателями вокруг комнаты игры воспринимается игроком вашей игры.

[Карточка темы](../Темы/Asset_Management-Audio.md#p-7e85ba12d228) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Listeners/audio_listener_orientation.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Listeners/audio_listener_orientation.htm)

## audio_listener_position

`audio_listener_position(x, y, z)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно изменить положение слушателя в 3D аудиопространстве.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `x` | `Real` | Обязательный | Положение х слушателя (по умолчанию 0). |
| `y` | `Real` | Обязательный | Положение y слушателя (по умолчанию 0). |
| `z` | `Real` | Обязательный | Положение z слушателя (по умолчанию 0). |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can change the position of the listener within the 3D audio space.

`x` — The x position of the listener (default 0).

`y` — The y position of the listener (default 0).

`z` — The z position of the listener (default 0).

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Если у вас есть несколько слушателей, используйте функцию audio_listener_set_position().
- Как вы можете видеть, по умолчанию позиция (0, 0, 0), но вы обычно используете эту функцию для перемещения слушателя с игровым объектом в вашей игре и таким образом изменить то, как звук, созданный излучателями, слышно игроком, например, в картине внизу игры, в списке объекта игрока, который будет настраивать слушателя, что приведет к "изменениям" звука от различных излучателей по мере движения игрока вокруг уровня:

[Карточка темы](../Темы/Asset_Management-Audio.md#p-8201da9b99f6) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Listeners/audio_listener_position.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Listeners/audio_listener_position.htm)

## audio_listener_set_orientation

`audio_listener_set_orientation(index, lookat_x, lookat_y, lookat_z, up_x, up_y, up_z)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно изменить ориентацию данного слушателя в пределах 3D аудиопространства. Индекс слушателя по умолчанию равен 0, но вы можете использовать функцию audio_get_listener_info() для получения различных индексов, доступных для целевой платформы.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Real` | Обязательный | Слушатель, который устанавливает ориентацию. |
| `lookat_x` | `Real` | Обязательный | Вектор х (по умолчанию 0). |
| `lookat_y` | `Real` | Обязательный | Вектор y (по умолчанию 0). |
| `lookat_z` | `Real` | Обязательный | Вектор z-образец (по умолчанию -1). |
| `up_x` | `Real` | Обязательный | Вектор x вверх (по умолчанию 0). |
| `up_y` | `Real` | Обязательный | Вектор y вверх (по умолчанию 1). |
| `up_z` | `Real` | Обязательный | Вектор z вверх (по умолчанию 0). |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can change the orientation of the given listener within the 3D audio space. The default listener index is 0, but you can use the function audio_get_listener_info() to get the different indices available for the target platform.

`index` — The listener to set the orientation of.

`lookat_x` — The x look vector (default 0).

`lookat_y` — The y look vector (default 0).

`lookat_z` — The z look vector (default -1).

`up_x` — The x up vector (default 0).

`up_y` — The y up vector (default 1).

`up_z` — The z up vector (default 0).

</details>

**Особенности применения**

- Вектор вектора и вектор вверх основан на значениях, которые определяются по данному относительному положению x, y и z, и по умолчанию (0, 0, 1) для вектора и (0, 1, 0) для вектора вверх, как показано в приведенной ниже иллюстрации:
- Изменение ориентации слушателя с этой функцией изменит то, как звук, созданный аудиоизлучателями вокруг комнаты игры, воспринимается игроком вашей игры.

[Карточка темы](../Темы/Asset_Management-Audio.md#p-93a33829807e) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Listeners/audio_listener_set_orientation.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Listeners/audio_listener_set_orientation.htm)

## audio_listener_set_position

`audio_listener_set_position(index, x, y, z)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно изменить положение слушателя в 3D аудиопространстве. Индекс слушателя по умолчанию равен 0, но вы можете использовать функцию audio_get_listener_info() для получения различных индексов, доступных для целевой платформы.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Real` | Обязательный | Слушатель получает данные (по умолчанию 0). |
| `x` | `Real` | Обязательный | Положение х слушателя (по умолчанию 0). |
| `y` | `Real` | Обязательный | Положение y слушателя (по умолчанию 0). |
| `z` | `Real` | Обязательный | Положение z слушателя (по умолчанию 0). |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can change the position of a given listener within the 3D audio space. The default listener index is 0, but you can use the function audio_get_listener_info() to get the different indices available for the target platform.

`index` — The listener to get the data for (default 0).

`x` — The x position of the listener (default 0).

`y` — The y position of the listener (default 0).

`z` — The z position of the listener (default 0).

</details>

**Особенности применения**

- Как вы видите, положение по умолчанию (0, 0, 0), но вы обычно используете эту функцию для перемещения слушателя с объектом игрока в вашей игре и таким образом изменения способа звука, создаваемого излучателями, слышно игроком, например, в образе игры сверху вниз, в списке объекта игрок устанавливает слушатель, который заставит звук от различных излучателей "изменить" по мере движения игрока вокруг уровня:

[Карточка темы](../Темы/Asset_Management-Audio.md#p-a6cc595b3877) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Listeners/audio_listener_set_position.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Listeners/audio_listener_set_position.htm)

## audio_listener_set_velocity

`audio_listener_set_velocity(index, x, y, z)` → `Undefined`

**Статус** — Pure=`false`.

Функция служит для того, чтобы дать данному слушателю эффект Допплера и имитировать звуковое движение на основе вектора, который выведен из данного относительного положения x, y и z. Индекс слушателя по умолчанию равен 0, но вы можете использовать функцию audio_get_listener_info() для получения различных индексов, доступных для целевой платформы.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Real` | Обязательный | Слушатель получает данные (по умолчанию 0). |
| `x` | `Real` | Обязательный | Скорость х слушателя (по умолчанию 0). |
| `y` | `Real` | Обязательный | Скорость у слушателя (по умолчанию 0). |
| `z` | `Real` | Обязательный | Скорость z слушателя (по умолчанию 0). |

Подсказка имён компилятора — `audio_listener_set_velocity(index, vx,vy,vz)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to give the given listener Doppler effects and simulate audio motion based on the vector that is resolved from the given relative x, y and z positions. The default listener index is 0, but you can use the function audio_get_listener_info() to get the different indices available for the target platform.

`index` — The listener to get the data for (default 0).

`x` — The x velocity of the listener (default 0).

`y` — The y velocity of the listener (default 0).

`z` — The z velocity of the listener (default 0).

</details>

**Особенности применения**

- Если слушатель никогда не двигается, или движение не является постоянным движением, вам обычно не нужно устанавливать эти значения, но, например, если вы делаете игру с прокрутки, в которой игрок имеет постоянное движение вниз к верху, а враги - постоянное движение сверху вниз, вы установите слушатель и излучатель скорости (для эмиссий вы используете audio_emitter_velocity()) на соответствующие векторы для моделирования правильного эффекта Доплера, когда они движутся мимо примера объекта игрока.
- На рисунке ниже показано, как это можно установить для приведенной выше игры:

[Карточка темы](../Темы/Asset_Management-Audio.md#p-af951735abf9) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Listeners/audio_listener_set_velocity.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Listeners/audio_listener_set_velocity.htm)

## audio_listener_velocity

`audio_listener_velocity(vx, vy, vz)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция может использоваться для получения эффекта доплера и имитации звукового движения на основе вектора, который определяется по данному относительному положению x, y и z.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `vx` | `Real` | Обязательный | Компонент скорости x слушателя (по умолчанию 0). |
| `vy` | `Real` | Обязательный | Компонент скорости y слушателя (по умолчанию 0). |
| `vz` | `Real` | Обязательный | z компонент скорости слушателя (по умолчанию 0). |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to give the listener Doppler effects and simulate audio motion based on the vector that is resolved from the given relative x, y and z positions.

`vx` — The x velocity component of the listener (default 0).

`vy` — The y velocity component of the listener (default 0).

`vz` — The z velocity component of the listener (default 0).

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ, если у вас есть несколько слушателей, вы должны использовать функцию audio_listener_set_velocity().
- На рисунке ниже показано, как это можно установить для приведенной выше игры:

[Карточка темы](../Темы/Asset_Management-Audio.md#p-b2c8b9378c5e) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Listeners/audio_listener_velocity.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Listeners/audio_listener_velocity.htm)

## audio_master_gain

`audio_master_gain(gain)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно установить абсолютную ценность глобального объема всех звуков и музыки.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `gain` | `Real` | Обязательный | Значение глобального объема (0-1). |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can set the absolute value for the global volume of all sounds and music.

`gain` — Value for the global volume (0 to 1).

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Эта функция устанавливает главный выигрыш слушателя по умолчанию. Используйте audio_set_master_gain, чтобы установить главный выигрыш для конкретного слушателя.
- Звуковые устройства и/или операционные системы иногда могут пытаться изменить амплитуду звука, чтобы защитить пользователя от звуков, которые в противном случае были бы очень громкими, например, путем нормализации звукового потока или выреза амплитуды до 1. Как это удаётся сделать, является специфичной для аудиоприбора или ОС, который обрабатывает звук вашей игры.
- Используйте db_to_lin и lin_to_db для перерасчета между линейными прибылью и выгодами, выраженными в децибелах (dB).
- Он основан на линейной шкале от 0 (тихонько) до любого значения, превышающего 0, хотя обычно вы можете считать максимальный объем 1.

[Карточка темы](../Темы/Asset_Management-Audio.md#p-5adb423b78e1) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_master_gain.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_master_gain.htm)

## audio_pause_all

`audio_pause_all()` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно сделать паузу на все звуки, которые сейчас играют.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can pause all sounds that are currently playing.

</details>

[Карточка темы](../Темы/Asset_Management-Audio.md#p-ce1f77c922dc) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_pause_all.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_pause_all.htm)

## audio_pause_sound

`audio_pause_sound(index)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно приостановить любой звук, который сейчас играет.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Id.Sound,Asset.GMSound` | Обязательный | Индекс звука, чтобы остановиться. |

Подсказка имён компилятора — `audio_pause_sound(soundid)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can pause any sound that is currently playing.

`index` — The index of the sound to pause.

</details>

[Карточка темы](../Темы/Asset_Management-Audio.md#p-098e53cbaa91) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_pause_sound.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_pause_sound.htm)

## audio_pause_sync_group

`audio_pause_sync_group(group_index)` → `Undefined`

**Статус** — Pure=`false`.

Данная функция останавливает данную синхронизированную группу, если она играет, а индекс группы является значением, возвращенным при создании группы с использованием функции audio_create_sync_group(). Это не остановит звук, и вызов audio_resume_sync_group(), начнёт играть с того же положения, в котором он был вновь приостановлен.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `group_index` | `Id.AudioSyncGroup` | Обязательный | Групповой индекс для паузы. |

Подсказка имён компилятора — `audio_pause_sync_group(sync_group_id)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will pause the given sync group if it is playing, with the group index being the value returned when you created the group using the function audio_create_sync_group(). This does not stop the sound, and calling audio_resume_sync_group(), will start it playing from the same position it was paused at again.

`group_index` — The group index to pause.

</details>

[Карточка темы](../Темы/Asset_Management-Audio.md#p-e06f2df857e7) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Synchronisation/audio_pause_sync_group.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Synchronisation/audio_pause_sync_group.htm)

## audio_play_in_sync_group

`audio_play_in_sync_group(group_index, sound_index)` → `Id.Buffer`

**Статус** — Pure=`false`.

С помощью функции можно назначить звук ранее созданной синхронизированной группе.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `group_index` | `Id.AudioSyncGroup` | Обязательный | Групповой индекс для присвоения звука. |
| `sound_index` | `Asset.GMSound` | Обязательный | b) индекс звука, который будет присваиваться группе. |

Подсказка имён компилятора — `audio_play_in_sync_group(sync_group_id,soundid)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can assign a sound to a previously created sync group.

`group_index` — The group index to assign the sound to.

`sound_index` — The sound index to be assigned to the group.

</details>

[Карточка темы](../Темы/Asset_Management-Audio.md#p-82464c2f068e) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Synchronisation/audio_play_in_sync_group.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Synchronisation/audio_play_in_sync_group.htm)

## audio_play_sound

`audio_play_sound(index, priority, loop, [gain], [offset], [pitch], [listener_mask])` → `Id.Sound`

**Статус** — Pure=`false`.

Запускает воспроизведение звука и возвращает ID этого голоса. Приоритет участвует в выборе звука при нехватке каналов. Флаг loop включает повтор. Сохраните ID, чтобы затем управлять этим воспроизведением отдельно.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Asset.GMSound` | Обязательный | Индекс звука, который нужно проиграть. |
| `priority` | `Real` | Обязательный | Установите приоритет канала для звука. |
| `loop` | `Bool` | Обязательный | Запускает звук или нет. |
| `gain` | `Real` | Необязательный | Устанавливает выигрыш от проигрываемого звука. |
| `offset` | `Real,Undefined` | Необязательный | Устанавливает выключение (в секундах) звука. |
| `pitch` | `Real` | Необязательный | Запускает звук. |
| `listener_mask` | `Real` | Необязательный | Установит маску проигрываемого звука. |

Подсказка имён компилятора — `audio_play_sound(soundid,priority,loops,[gain],[offset],[pitch],[listener_mask])`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function plays any Sound Asset in your game.

`index` — The index of the sound to play.

`priority` — Set the channel priority for the sound.

`loop` — Sets the sound to loop or not.

`gain` — Sets the gain of the sound played.

`offset` — Sets the start offset (in seconds) of the sound played.

`pitch` — Sets the pitch of the sound played.

`listener_mask` — Sets the listener mask of the sound played.

</details>

**Особенности применения**

- Audio Playback Entertainment Antertainment for the звук, когда он прекращает играть.
- Вы предоставляете звуковой актив и придаёте ему приоритет, который затем используется для определения того, как трактуются звуки, когда число воспроизведенных звуков превышает предел, установленный функцией audio_channel_num().
- Третий аргумент состоит в том, чтобы сделать звуковую петлю и установить ее на true, будет повторять звук до тех пор, пока он не прекратится вручную, а установка на false будет играть только один раз.
- Эта функция также возвращает уникальный индекс для воспроизведенного звука, который может храниться в переменной, чтобы вы могли позже остановить его или остановить.

[Карточка темы](../Темы/Asset_Management-Audio.md#p-fb97b7f35a52) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_play_sound.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_play_sound.htm)

## audio_play_sound_at

`audio_play_sound_at(index, x, y, z, falloff_ref, falloff_max, falloff_factor, loop, priority, [gain], [offset], [pitch], [listener_mask])` → `Id.Sound`

**Статус** — Pure=`false`.

С помощью функции можно использовать любой звуковой актив в заданном положении в аудиопространстве.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Asset.GMSound` | Обязательный | Индекс звука, который нужно проиграть. |
| `x` | `Real` | Обязательный | Положение x. |
| `y` | `Real` | Обязательный | У. |
| `z` | `Real` | Обязательный | Положение z. |
| `falloff_ref` | `Real` | Обязательный | Контрольный параметр отклонения от слушателя (зажим). |
| `falloff_max` | `Real` | Обязательный | Максимальное расстояние падения по отношению к слушателю. |
| `falloff_factor` | `Real` | Обязательный | Коэффициент офсетного учета (невыполнение 1). |
| `loop` | `Bool` | Обязательный | Помечает звук как петляющий или нет. |
| `priority` | `Real` | Обязательный | Установите приоритет канала для звука. |
| `gain` | `Real` | Необязательный | Устанавливает выигрыш от проигрываемого звука. |
| `offset` | `Real,Undefined` | Необязательный | Устанавливает выключение (в секундах) звука. |
| `pitch` | `Real` | Необязательный | Запускает звук. |
| `listener_mask` | `Real` | Необязательный | Установит маску проигрываемого звука. |

Подсказка имён компилятора — `audio_play_sound_at(soundid,x,y,z,falloff_ref_dist,falloff_max_dist,falloff_factor,loops,priority,[gain],[offset],[pitch],[listener_mask])`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can play any sound asset at a given position within the audio space.

`index` — The index of the sound to play.

`x` — The x position.

`y` — The y position.

`z` — The z position.

`falloff_ref` — The falloff reference relative to the listener (clamp).

`falloff_max` — The maximum falloff distance relative to the listener.

`falloff_factor` — The falloff factor (default 1).

`loop` — Flags the sound as looping or not.

`priority` — Set the channel priority for the sound.

`gain` — Sets the gain of the sound played.

`offset` — Sets the start offset (in seconds) of the sound played.

`pitch` — Sets the pitch of the sound played.

`listener_mask` — Sets the listener mask of the sound played.

</details>

**Особенности применения**

- Audio Playback Entertainment Antertainment for the звук, когда он прекращает играть.
- Вы даете звуковой индекс и затем распределяете его положение в 3D пространстве.
- Вы также можете установить расстояние падения (0 будет делать звук молча, по умолчанию 100), которое будет уменьшать звук по мере того, как он будет дальше от позиции слушателя.
- Следующие два аргумента заключаются в том, чтобы установить звук, чтобы петля или нет и придать приоритет звуку.

[Карточка темы](../Темы/Asset_Management-Audio.md#p-d3609b7a9a70) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_play_sound_at.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_play_sound_at.htm)

## audio_play_sound_ext

`audio_play_sound_ext(params)` → `Id.Sound`

**Статус** — Pure=`false`.

Эта функция играет любой звуковой актив в вашей игре с использованием любого сочетания параметров.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `params` | `Struct` | Обязательный | A struct, содержащий набор параметров воспроизведения. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function plays any sound asset in your game using any combination of parameters.

`params` — A struct containing a set of playback parameters.

</details>

**Особенности применения**

- Audio Playback Entertainment Antertainment for the звук, когда он прекращает играть.
- Функция принимает свои параметры как struct.

[Карточка темы](../Темы/Asset_Management-Audio.md#p-d1ee91945126) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_play_sound_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_play_sound_ext.htm)

## audio_play_sound_on

`audio_play_sound_on(emitter, sound, loop, priority, [gain], [offset], [pitch], [listener_mask])` → `Id.Sound`

**Статус** — Pure=`false`.

С помощью функции можно использовать любой звуковой актив через эмиттер, с любыми изменениями в степени, позиции, положении или скорости, влияющими на то, как пользователь слышит последний звук, который он играет.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `emitter` | `Id.AudioEmitter` | Обязательный | Индекс используемого эмиттера. |
| `sound` | `Asset.GMSound` | Обязательный | Индекс звука, который следует использовать. |
| `loop` | `Bool` | Обязательный | Помечает звук как петляющий или нет. |
| `priority` | `Real` | Обязательный | Установите приоритет канала для звука. |
| `gain` | `Real` | Необязательный | Устанавливает выигрыш от проигрываемого звука. |
| `offset` | `Real,Undefined` | Необязательный | Устанавливает выключение (в секундах) звука. |
| `pitch` | `Real` | Необязательный | Запускает звук. |
| `listener_mask` | `Real` | Необязательный | Установит маску проигрываемого звука. |

Подсказка имён компилятора — `audio_play_sound_on(emitterid,soundid,loops,priority,[gain],[offset],[pitch],[listener_mask])`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can play any sound asset through an emitter, with any changes to the emitter gain, position, pitch or velocity affecting how the user hears the final sound being played.

`emitter` — The index of the emitter to use.

`sound` — The index of the sound to use.

`loop` — Flags the sound as looping or not.

`priority` — Set the channel priority for the sound.

`gain` — Sets the gain of the sound played.

`offset` — Sets the start offset (in seconds) of the sound played.

`pitch` — Sets the pitch of the sound played.

`listener_mask` — Sets the listener mask of the sound played.

</details>

**Особенности применения**

- Audio Playback Entertainment Antertainment for the звук, когда он прекращает играть.
- Вы предоставляете индекс эмиссии для использования, звуковой актив, который будет воспроизведен, и затем указывает, должен ли звук вращаться или нет.
- Эта функция также возвращает уникальный индекс для воспроизведенного звука, который может храниться в переменной, чтобы вы могли позже остановить его или остановить.

[Карточка темы](../Темы/Asset_Management-Audio.md#p-9a963b33b052) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Emitters/audio_play_sound_on.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Emitters/audio_play_sound_on.htm)

## audio_queue_sound

`audio_queue_sound(queueindex, bufferid, bufferoffset, bufferlength)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция добавляет данные из буфера в звуковую очередь, которую вы ранее создали с помощью функции audio_create_play_queue().

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `queueindex` | `Real` | Обязательный | Указатель очереди для добавления. |
| `bufferid` | `Id.Buffer` | Обязательный | Ѕухта, чтобы добавить в очередь. |
| `bufferoffset` | `Real` | Обязательный | Зачет в буфере источника начинается с. |
| `bufferlength` | `Real` | Обязательный | Длина буфера (число байтов в буфере). |

Подсказка имён компилятора — `audio_queue_sound(queueId, buffer_id, offset, length)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will add the data from a buffer into the audio queue that you previously created using the function audio_create_play_queue().

`queueindex` — The index of the queue to add to.

`bufferid` — The buffer to add to the queue.

`bufferoffset` — The offset within the source buffer to start from.

`bufferlength` — The length of the buffer (the number of the bytes in the buffer).

</details>

[Карточка темы](../Темы/Asset_Management-Audio.md#p-5440b7467835) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Buffers/audio_queue_sound.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Buffers/audio_queue_sound.htm)

## audio_resume_all

`audio_resume_all()` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно возобновить все звуки, которые были приостановлены ранее.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can resume all sounds that have been paused previously.

</details>

[Карточка темы](../Темы/Asset_Management-Audio.md#p-63d8202114a5) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_resume_all.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_resume_all.htm)

## audio_resume_sound

`audio_resume_sound(index)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно возобновить любой звук, который в настоящее время приостановлен (после использования функции audio_pause_sound()).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Asset.GMSound,Id.Sound` | Обязательный | Индекс звука, который должен возобновиться. |

Подсказка имён компилятора — `audio_resume_sound(soundid)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can resume any sound that is currently paused (after using the function audio_pause_sound()).

`index` — The index of the sound to resume.

</details>

**Особенности применения**

- Звук может быть либо единым объектом звука (индекс отдельных воспроизведенных звуков может храниться в переменной при использовании функции audio_play_sound() или audio_play_sound_at()), либо звуковым активом, и в этом случае все объектные примеры данного звука будут вновь запущены.

[Карточка темы](../Темы/Asset_Management-Audio.md#p-a45c0d14cbb6) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_resume_sound.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_resume_sound.htm)

## audio_resume_sync_group

`audio_resume_sync_group(group_index)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция возобновит работу данной синхронизированной группы, если она играет и ранее была приостановлена (используя функцию audio_pause_sync_group). Индекс группы является значением, возвращаемым при создании группы с использованием функции audio_create_sync_group().

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `group_index` | `Id.AudioSyncGroup` | Обязательный | Группа индекс будет возобновлена. |

Подсказка имён компилятора — `audio_resume_sync_group(sync_group_id)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will resume the given sync group if it is playing and has previously been paused (using the function audio_pause_sync_group). The group index is the value returned when you created the group using the function audio_create_sync_group().

`group_index` — The group index to resume.

</details>

[Карточка темы](../Темы/Asset_Management-Audio.md#p-ee2e4e095053) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Synchronisation/audio_resume_sync_group.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Synchronisation/audio_resume_sync_group.htm)

## audio_set_listener_mask

`audio_set_listener_mask(mask)` → `Undefined`

**Статус** — Pure=`false`.

При использовании нескольких слушателей в системе вы можете установить бит-маск для звука и услышать его только от знаменующего слушателя.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `mask` | `String` | Обязательный | Данные бит-маски, которые будут установлены для слушателей |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

When using multiple listeners on a system, you can set the bit-mask for a sound and have it heard from the flagged listener only.

`mask` — The bit-mask data to set for the listeners

</details>

[Карточка темы](../Темы/Asset_Management-Audio.md#p-77dabfc123b8) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Listeners/audio_set_listener_mask.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Listeners/audio_set_listener_mask.htm)

## audio_set_master_gain

`audio_set_master_gain(listenerindex, gain)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно установить абсолютное значение для глобального объема всех звуков и музыки для конкретного слушателя. Индекс слушателя по умолчанию равен 0, но вы можете использовать функцию audio_get_listener_info() для получения различных индексов, доступных для целевой платформы.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `listenerindex` | `Real,Id.AudioListener` | Обязательный | Индекс слушателя, чтобы установить прибыль. |
| `gain` | `Real` | Обязательный | Значение глобального объема (0-1). |

Подсказка имён компилятора — `audio_set_master_gain(listenerIndex, gain)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can set the absolute value for the global volume of all sounds and music for a specific listener. The default listener index is 0, but you can use the function audio_get_listener_info() to get the different indices available for the target platform.

`listenerindex` — The index of the listener to set the gain on.

`gain` — Value for the global volume (0 to 1).

</details>

**Особенности применения**

- Используйте db_to_lin и lin_to_db для перерасчета между линейными прибылью и выгодами, выраженными в децибелах (dB).
- Индекс слушателя по умолчанию равен 0, но вы можете использовать функцию audio_get_listener_info для получения различных индексов, доступных для целевой платформы.

[Карточка темы](../Темы/Asset_Management-Audio.md#p-f072c6c5290f) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_set_master_gain.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_set_master_gain.htm)

## audio_sound_gain

`audio_sound_gain(index, volume, [time])` → `Undefined`

**Статус** — Pure=`false`.

Меняет громкость звука. Длительность перехода задаётся в миллисекундах. При нулевой длительности громкость меняется сразу.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Asset.GMSound,Id.Sound` | Обязательный | Индекс звука, который определяет прибыль. |
| `volume` | `Real` | Обязательный | Значение для музыкального тома. |
| `time` | `Real` | Необязательный | Длина изменения прибыли в миллисекундах. |

Подсказка имён компилятора — `audio_sound_gain(index,level,[time])`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can fade a sound in or out over a given length of time, or it can be used to set the sound gain instantly.

`index` — The index of the sound to set the gain for.

`volume` — Value for the music volume.

`time` — The length for the change in gain in milliseconds.

</details>

**Особенности применения**

- Звуковые устройства и/или операционные системы иногда могут пытаться изменить амплитуду звука, чтобы защитить пользователя от звуков, которые в противном случае были бы очень громкими, например, путем нормализации звукового потока или выреза амплитуды до 1. Как это удаётся сделать, является специфичной для аудиоприбора или ОС, который обрабатывает звук вашей игры.
- Используйте db_to_lin и lin_to_db для перерасчета между линейными прибылью и выгодами, выраженными в децибелах (dB).
- Прибыль от активов по умолчанию — это стоимость ползунка "Волм" в "The Sound Editor:
- Время измеряется в миллисекундах, и функция требует, чтобы вы ввели окончательный уровень прибыли для звука, который должен быть достигнут к концу этого времени.
- Эта функция повлияет на все объектные примеры звука, которые в настоящее время играют в зале, если индекс является надежным активом, и конечным объемом будет объем, в котором будут воспроизведены все дополнительные объектные примеры звука.

[Карточка темы](../Темы/Asset_Management-Audio.md#p-1a3e4702dd4b) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_sound_gain.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_sound_gain.htm)

## audio_sound_get_asset

`audio_sound_get_asset(index)` → `Asset.GMSound`

**Статус** — Pure=`true`.

Эта функция возвращает Sound Assesset, который был использован для воспроизведения ID данного Sound Object. Звук должен быть активным (т.е. в настоящее время играет) для этой функции, чтобы вернуть правильное значение, иначе он создаст фатальную ошибку.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Id.Sound` | Обязательный | Голосовой индекс звука. |

Подсказка имён компилятора — `audio_sound_get_asset(voiceIndex)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the Sound Asset that was used to play the given Sound Instance ID. The sound must be active (i.e. currently playing) for this function to return the correct value, otherwise it will throw a fatal error.

`index` — The voice index of the sound.

</details>

**Особенности применения**

- В Create-м событии он играет звук, сохраняя свой звуковой пример объекта в переменной.
- В событии Key Press - Space он получает актив, используемый для воспроизведения ранее хранимого примера звукового объекта.
- Таким образом, актив, который эта функция возвращает для звука может быть повторно использован для воспроизведения того же звука снова.

[Карточка темы](../Темы/Asset_Management-Audio.md#p-57f6a282b056) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_sound_get_asset.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_sound_get_asset.htm)

## audio_sound_get_audio_group

`audio_sound_get_audio_group(sound_index)` → `Asset.GMAudioGroup`

**Статус** — Pure=`true`.

Эта функция возвращает индекс аудиогруппы, связанный с данным звуковым индексом.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `sound_index` | `Asset.GMSound,Id.Sound` | Обязательный | Указатель звука, звуковая группа которого должна быть извлечена. |

Подсказка имён компилятора — `audio_sound_get_audio_group(index)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will return the index of the audio group that is associated with the given sound index.

`sound_index` — The index of the sound whose audio group should be retrieved.

</details>

[Карточка темы](../Темы/Asset_Management-Audio.md#p-d6b3fe910584) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Groups/audio_sound_get_audio_group.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Groups/audio_sound_get_audio_group.htm)

## audio_sound_get_gain

`audio_sound_get_gain(index)` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает текущую прибыльность данного звука.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Asset.GMSound,Id.Sound` | Обязательный | Индекс звука, чтобы получить прибыль. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will return the current gain value for the given sound.

`index` — The index of the sound to get the gain of.

</details>

**Особенности применения**

- Используйте db_to_lin и lin_to_db для перерасчета между линейными прибылью и выгодами, выраженными в децибелах (dB).
- Звук может быть либо отсылкой к индексу проигрываемого индивидуального звука, который хранится в переменной при использовании функции audio_play_sound() или audio_play_sound_at(), либо фактическим звуковым активом Asset Browser.
- Прибыль обычно рассчитывается как значение от 0 до 1, но на некоторых платформах вы можете получить прибыль более чем в 1, хотя значение 1 считается «полным объемом», и что-либо большее может ввести аудиорезюмирование.

[Карточка темы](../Темы/Asset_Management-Audio.md#p-dd3ea28c44a3) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_sound_get_gain.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_sound_get_gain.htm)

## audio_sound_get_listener_mask

`audio_sound_get_listener_mask(soundid)` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает бит-маскированные данные, определяющие, с какого звука должны быть воспроизведены звуки.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `soundid` | `Asset.GMSound,Id.Sound` | Обязательный | Уникальный идентификатор звука, чтобы получить маску |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will return the bit-mask data that defines which audio listeners a sound should be played from.

`soundid` — The unique ID of the sound to get the mask of

</details>

**Особенности применения**

- Дополнительная информация приведена в разделе, посвященном звукослушателям.

[Карточка темы](../Темы/Asset_Management-Audio.md#p-1f58fac38385) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_sound_get_listener_mask.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_sound_get_listener_mask.htm)

## audio_sound_get_loop

`audio_sound_get_loop(index)` → `Bool`

**Статус** — Pure=`true`.

Эта функция повторит состояние секции петли игрового звука.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Id.Sound` | Обязательный | Индекс звука, у которого происходит восстановление профиля. |

Подсказка имён компилятора — `audio_sound_get_loop(voiceIndex)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will return the state of a playing sound's loop section.

`index` — The index of the sound whose loop section state is retrieved.

</details>

[Карточка темы](../Темы/Asset_Management-Audio.md#p-3009d628b2e2) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Loop_Points/audio_sound_get_loop.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Loop_Points/audio_sound_get_loop.htm)

## audio_sound_get_loop_end

`audio_sound_get_loop_end(index)` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает смещение (в секундах) конца профиля звука.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Asset.GMSound,Id.Sound` | Обязательный | Указатель звука, конец цикла которого извлечен. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will return the offset (in seconds) of the end of a sound's loop section.

`index` — The index of the sound whose loop-end is retrieved.

</details>

[Карточка темы](../Темы/Asset_Management-Audio.md#p-5c7d57782441) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Loop_Points/audio_sound_get_loop_end.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Loop_Points/audio_sound_get_loop_end.htm)

## audio_sound_get_loop_start

`audio_sound_get_loop_start(index)` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает смещение (в секундах) начала профиля звука.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Asset.GMSound,Id.Sound` | Обязательный | Указатель звука, запуск которого извлечен. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will return the offset (in seconds) of the start of a sound's loop section.

`index` — The index of the sound whose loop-start is retrieved.

</details>

[Карточка темы](../Темы/Asset_Management-Audio.md#p-a519566ac873) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Loop_Points/audio_sound_get_loop_start.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Loop_Points/audio_sound_get_loop_start.htm)

## audio_sound_get_pitch

`audio_sound_get_pitch(index)` → `Real`

**Статус** — Pure=`true`.

Эта функция может использоваться для получения звука.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Asset.GMSound,Id.Sound` | Обязательный | Индекс звука, чтобы получить отчёт. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to get the pitch of a given sound.

`index` — The index of the sound to get the pitch of.

</details>

**Особенности применения**

- Звук может быть либо отсылкой к индексу проигрываемого индивидуального звука, который хранится в переменной при использовании функций audio_play_sound() или audio_play_sound_at(), либо фактическим звуковым активом из Asset Browser.

[Карточка темы](../Темы/Asset_Management-Audio.md#p-5aa8d1e08b94) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_sound_get_pitch.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_sound_get_pitch.htm)

## audio_sound_get_track_position

`audio_sound_get_track_position(index)` → `Real`

**Статус** — Pure=`true`.

Эта функция получит место (в секундах) в звуковом файле для воспроизведения звука.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Asset.GMSound,Id.Sound` | Обязательный | Индекс звука, чтобы получить игровое положение. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will get the position (in seconds) within the sound file for the sound to play from.

`index` — The index of the sound to get the play position of.

</details>

**Особенности применения**

- Функция может принимать ID Sound Asset или Sound Object.

[Карточка темы](../Темы/Asset_Management-Audio.md#p-8cb8a2ab0fd3) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_sound_get_track_position.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_sound_get_track_position.htm)

## audio_sound_is_playable

`audio_sound_is_playable(index)` → `Bool`

**Статус** — Pure=`true`.

Эта функция может использоваться для проверки возможности использования данного индекса звука в настоящее время.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Asset.GMSound,Id.Sound` | Обязательный | Указатель звука, который нужно проверить. |

Подсказка имён компилятора — `audio_sound_is_playable(soundid)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to check if the given sound index can be played currently.

`index` — The index of the sound to check.

</details>

**Особенности применения**

- Это необходимо из-за того, что на целевой платформе HTML5 проигрывается и не транслируется звук, и если звук может быть проигран, то он возвращается true, а если нет - false.

[Карточка темы](../Темы/Asset_Management-Audio.md#p-6bbd0d9afd30) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_sound_is_playable.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_sound_is_playable.htm)

## audio_sound_length

`audio_sound_length(index)` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает длину данного звука в секунды.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Asset.GMSound,Id.Sound` | Обязательный | Указатель звука, который нужно проверить. |

Подсказка имён компилятора — `audio_sound_length(soundid)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the length of the given sound in seconds.

`index` — The index of the sound to check.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ для аудиотоков, созданных в режиме работы HTML5 и GX.games, эта функция может вернуться -1, если она будет вызвана до того, как время запуска сможет получить длину звукового потока.
- ПРИМЕЧАНИЕ Напоминание будет включаться примерно в то же время, когда звук прекратится. Вы также можете использовать Audio Playback Ended, если вам нужно выполнить какой-то код в то самое время, когда воспроизведение звука заканчивается.
- Звук может быть либо отсылкой к индексу для отдельного проигрываемого случая звука, который был занесен в переменную при использовании любой из функций audio_play_sound_, либо фактическим звуковым активом из Asset Browser.

[Карточка темы](../Темы/Asset_Management-Audio.md#p-fe71744b2228) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_sound_length.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_sound_length.htm)

## audio_sound_loop

`audio_sound_loop(index, state)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция будет определять состояние секции петли игрового звука.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Id.Sound` | Обязательный | Индекс изменения звука. |
| `state` | `Bool` | Обязательный | Положение, согласно которому участок цикла должен быть установлен. |

Подсказка имён компилятора — `audio_sound_loop(voiceIndex, loopState)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will set the state of a playing sound's loop section.

`index` — The index of the sound to change.

`state` — The state that the loop section should be set to.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Данная функция устанавливает состояние цикла проигрывающего звука, но звук не вращается, если положение трека уже миновало конечную точку цикла. Установить положение трека в положение перед конечной точкой петли с использованием audio_sound_set_track_position или установить концовую точку петли за положением дорожки, с тем чтобы можно было достичь конечной точки.

[Карточка темы](../Темы/Asset_Management-Audio.md#p-2f4ece8d37c7) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Loop_Points/audio_sound_loop.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Loop_Points/audio_sound_loop.htm)

## audio_sound_loop_end

`audio_sound_loop_end(index, time)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция будет устанавливать смещение (в секундах) конца профиля звука.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Asset.GMSound,Id.Sound` | Обязательный | Индекс изменения звука. |
| `time` | `Real` | Обязательный | Смещение (в секундах) для установки конца петля. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will set the offset (in seconds) of the end of a sound's loop section.

`index` — The index of the sound to change.

`time` — The offset (in seconds) to set the end of the loop section to.

</details>

[Карточка темы](../Темы/Asset_Management-Audio.md#p-1fbdb0ce5a35) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Loop_Points/audio_sound_loop_end.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Loop_Points/audio_sound_loop_end.htm)

## audio_sound_loop_start

`audio_sound_loop_start(index, time)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция будет устанавливать смещение (в секундах) начала профиля звука.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Asset.GMSound,Id.Sound` | Обязательный | Индекс изменения звука. |
| `time` | `Real` | Обязательный | Смещение (в секундах) для установки на начало участка цикла. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will set the offset (in seconds) of the start of a sound's loop section.

`index` — The index of the sound to change.

`time` — The offset (in seconds) to set the start of the loop section to.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Точка начала цикла должна быть установлена перед конечной точкой цикла. 0,0 указывает начало звука.

[Карточка темы](../Темы/Asset_Management-Audio.md#p-b86ec2e9a10f) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Loop_Points/audio_sound_loop_start.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Loop_Points/audio_sound_loop_start.htm)

## audio_sound_pitch

`audio_sound_pitch(index, pitch)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция изменяет поле данного звукового актива или объекта.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Asset.GMSound,Id.Sound` | Обязательный | Индекс изменения звука. |
| `pitch` | `Real` | Обязательный | Множитель полей (по умолчанию 1). |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function changes the pitch of the given sound asset or instance.

`index` — The index of the sound to change.

`pitch` — The pitch multiplier (default 1).

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Приведенные выше зажимные значения представляют собой то, что GameMaker пытается зафиксировать диапазон, но это значение не гарантировано на всех целевых платформах. iOS, например, зажимы на (1/256-8), поэтому вам, возможно, потребуется экспериментировать на каждой целевой платформе и иметь различные версии звукового ресурса, каждый из которых предварительно переключен, если вы потребуете более высоких или низких октавных значений.
- Звук может быть либо отсылкой к индексу проигрываемого индивидуального звука, который хранится в переменной при использовании функции audio_play_sound() или audio_play_sound_at(), либо фактическим звуковым активом Asset Browser.
- Аргументы в пользу пота - это множитель, поскольку входное значение умножает текущую паузу на эту величину, поэтому значение по умолчанию 1 не меняется, а значение менее 1 опускается и больше чем 1 повышает подача.

[Карточка темы](../Темы/Asset_Management-Audio.md#p-868cd5beae70) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_sound_pitch.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_sound_pitch.htm)

## audio_sound_set_listener_mask

`audio_sound_set_listener_mask(soundid, mask)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция может использоваться для установки бит-маски для звука, с тем чтобы она играла только от тех слушателей, которые указаны.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `soundid` | `Asset.GMSound,Id.Sound` | Обязательный | Единственный идентификатор звука, который запускает маску |
| `mask` | `Real` | Обязательный | Данные с битмаской для звука |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to set the the bit-mask for a sound so that it will play only from those listeners specified.

`soundid` — The unique ID of the sound to set the mask of

`mask` — The bitmask data to set for the sound

</details>

**Особенности применения**

- Вы можете создать маленькую маску с помощью audio_get_listener_info(), а затем с помощью битуми или () для создания заказной маски с теми слушателями, от которых вам нужен звук, и затем применить эту заказную маску к звуку после того, как вы его проиграли.
- Эта функция может использоваться только на звуке после того, как она будет включена и требует идентификации звука, как это было возвращено функцией, используемой для воспроизведения звука.

[Карточка темы](../Темы/Asset_Management-Audio.md#p-b6daab9fcd44) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_sound_set_listener_mask.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_sound_set_listener_mask.htm)

## audio_sound_set_track_position

`audio_sound_set_track_position(index, time)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция будет определять положение (в секундах) для данного звукового идентификатора или актива.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Asset.GMSound,Id.Sound` | Обязательный | Индекс изменения звука. |
| `time` | `Real` | Обязательный | Время (в секундах) установки начальной точки. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will set the position (in seconds) for the given sound ID or asset.

`index` — The index of the sound to change.

`time` — The time (in seconds) to set the start point to.

</details>

**Особенности применения**

- Поставляемый "индекс" может быть либо единственным объектом звука (как он возвращен из audio_play_sound()), либо надежным активом (например, добавленным через Asset Browser).
- Эта функция изменит положение трека для текущего звука или его следующего спектакля (в случае наличия надежного актива).

[Карточка темы](../Темы/Asset_Management-Audio.md#p-75222e40d075) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_sound_set_track_position.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_sound_set_track_position.htm)

## audio_start_recording

`audio_start_recording(recorder_index)` → `Real`

**Статус** — Pure=`false`.

Эта функция начнет запись аудио с индикированного источника записи.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `recorder_index` | `Real` | Обязательный | Индекс источника записи. |

Подсказка имён компилятора — `audio_start_recording(recorder_num)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will start recording audio from the recorder source indexed.

`recorder_index` — The index of the recorder source to use.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Большинство платформ поддерживают звукозапись в той или иной форме, но это не означает, что все устройства будут разрешать ее, даже если платформа это сделает, так что вы должны всегда проверять, чтобы функция audio_get_recorder_count() возвращала значение больше 0 для проверки наличия записывающих устройств до использования остальных функций записи.
- ПРИМЕЧАНИЕ на платформах, таких как Android, где может потребоваться разрешение на запись звука, когда пользователь отказывает в этом, записывающий аппарат будет оставаться активным и ничего не будет записываться. Такой магнитофон может быть закрыт, как обычно, с помощью аудио_stop_записи.
- Функция возвращает индекс канала, который может использоваться для проверки значения в асинкическом событии.
- Обратите внимание, что после асинхронного события звук во временном буфере будет стерт, так что вы должны копировать его данные в заказный буфер, который вы ранее создали.

[Карточка темы](../Темы/Asset_Management-Audio.md#p-420c5574c134) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Buffers/audio_start_recording.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Buffers/audio_start_recording.htm)

## audio_start_sync_group

`audio_start_sync_group(group_index)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно начать играть ранее созданную группу синхронизации. Аудиосинхронная группа может быть создана с функцией audio_create_sync_group().

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `group_index` | `Id.AudioSyncGroup` | Обязательный | Групповый индекс для игры. |

Подсказка имён компилятора — `audio_start_sync_group(sync_group_id)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can start playing a previously created sync group. An audio sync group can be created with the function audio_create_sync_group().

`group_index` — The group index to play.

</details>

[Карточка темы](../Темы/Asset_Management-Audio.md#p-a2f59211c981) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Synchronisation/audio_start_sync_group.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Synchronisation/audio_start_sync_group.htm)

## audio_stop_all

`audio_stop_all()` → `Undefined`

**Статус** — Pure=`false`.

Эта функция остановит все звуки, которые сейчас играют.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will stop all sounds that are currently playing.

</details>

**Особенности применения**

- Эта функция инициирует Audio Playbackd Async Action для каждого случая звукового объекта, на который она влияет.
- Это также удалит любые очерченные буферы в очереди звукового буфера и запустит события звукового воспроизведения для каждого буфера, а ключ "queue_shutdown" будет установлен на 1.

[Карточка темы](../Темы/Asset_Management-Audio.md#p-ac100553e65f) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_stop_all.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_stop_all.htm)

## audio_stop_recording

`audio_stop_recording(channel_index)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция прекратит запись на данном канале записи (индекс канала возвращается, когда вы называете функцию audio_start_recording()).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `channel_index` | `Real` | Обязательный | Остановить указатель канала записи. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will stop recording on the given recorder channel (the channel index is returned when you call the function audio_start_recording()).

`channel_index` — The index of the recorder channel to stop.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Большинство платформ поддерживают звукозапись в той или иной форме, но это не означает, что все устройства будут разрешать ее, даже если платформа это сделает, так что вы должны всегда проверять, чтобы функция audio_get_recorder_count() возвращала значение больше 0 для проверки наличия записывающих устройств до использования остальных функций записи.

[Карточка темы](../Темы/Asset_Management-Audio.md#p-c0f5a0aae21f) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Buffers/audio_stop_recording.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Buffers/audio_stop_recording.htm)

## audio_stop_sound

`audio_stop_sound(index)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция остановит данный звук, если он в настоящее время проигрывается. Это включает все звуки, которые были приостановлены с использованием audio_pause_sound или audio_pause_all.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Asset.GMSound,Id.Sound` | Обязательный | Указатель звука, который нужно остановить. |

Подсказка имён компилятора — `audio_stop_sound(soundid)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will stop the given sound if it is currently playing. This includes all sounds that have been paused using audio_pause_sound or audio_pause_all.

`index` — The index of the sound to stop.

</details>

**Особенности применения**

- Эта функция инициирует Audio Playbackd Async Action для каждого случая звукового объекта, на который она влияет.
- Звук может быть либо единым объектом звука (индекс отдельных воспроизведенных звуков может храниться в переменной при использовании функции audio_play_sound или audio_play_sound_at), либо звуковым активом, и в этом случае все объектные примеры данного звука будут остановлены.
- Если вы пройдёте его через ID Audio Queue, он удалит все буферы из этой очереди и запустит событие Audio Playback для каждого буфера, с ключом "queue_shutdown" будет установлен на 1.

[Карточка темы](../Темы/Asset_Management-Audio.md#p-f8d1f3ef7645) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_stop_sound.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_stop_sound.htm)

## audio_stop_sync_group

`audio_stop_sync_group(group_index)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция останавливает заданную синхронизированную группу, если она играет, при этом индекс группы является значением, возвращенным при создании группы с использованием функции audio_create_sync_group().

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `group_index` | `Id.AudioSyncGroup` | Обязательный | Групповый индекс, чтобы прекратить играть. |

Подсказка имён компилятора — `audio_stop_sync_group(sync_group_id)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will stop the given sync group if it is playing, with the group index being the value returned when you created the group using the function audio_create_sync_group().

`group_index` — The group index to stop playing.

</details>

[Карточка темы](../Темы/Asset_Management-Audio.md#p-9436bbcb63ca) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Synchronisation/audio_stop_sync_group.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Synchronisation/audio_stop_sync_group.htm)

## audio_sync_group_debug

`audio_sync_group_debug(group_index)` → `Undefined`

**Статус** — Pure=`false`.

Функция служит для отображения отладочной информации о любой конкретной синхронизированной группе (индекс группы - это значение, возвращенное при создании группы с помощью функции audio_create_sync_group(). Вы можете позвонить в функцию со значением -1, чтобы выключить накладку.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `group_index` | `Id.AudioSyncGroup` | Обязательный | Групповой индекс для отладки, или -1, для отключения отладки. |

Подсказка имён компилятора — `audio_sync_group_debug(sync_group_id)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to display debug information about any given sync group (the group index is the value returned when the group was created using the function audio_create_sync_group()). You can call the function with a value of -1 to switch off the overlay.

`group_index` — The group index to debug, or -1 to switch off the debugging.

</details>

**Особенности применения**

- Эта функция отображает отладочную информацию о любой конкретной синхронизированной группе (индекс группы - это значение, возвращенное при создании группы с использованием функции audio_create_sync_group).
- Когда вы отключаете аудиосинхронные группы, накладка показывает:
- Обратите внимание, что для общего отладки звука у вас также есть функция audio_debug.

[Карточка темы](../Темы/Asset_Management-Audio.md#p-2554825ed0f9) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Synchronisation/audio_sync_group_debug.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Synchronisation/audio_sync_group_debug.htm)

## audio_sync_group_get_track_pos

`audio_sync_group_get_track_pos(group_index)` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает текущее положение воспроизведения данной синхронизированной группы. Индекс группы - это значение возвращенное, когда вы создали группу с использованием функции audio_create_sync_group(), и обратный показатель - время в секундах, которое играли треки.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `group_index` | `Id.AudioSyncGroup` | Обязательный | Для получения позиции группового индекса. |

Подсказка имён компилятора — `audio_sync_group_get_track_pos(sync_group_id)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the current play position of the given sync group. The group index is the value returned when you created the group using the function audio_create_sync_group(), and the return value is the time in seconds that the tracks have been playing.

`group_index` — The group index to get the position of.

</details>

[Карточка темы](../Темы/Asset_Management-Audio.md#p-510993c78a7c) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Synchronisation/audio_sync_group_get_track_pos.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Synchronisation/audio_sync_group_get_track_pos.htm)

## audio_sync_group_is_paused

`audio_sync_group_is_paused(group_index)` → `Bool`

**Статус** — Pure=`true`.

Функция служит для проверки того, не задерживается ли какой-либо звук в синхронизированной группе. Вы обязаны предоставить синхронизированный идентификатор группы, возвращенный функцией audio_create_sync_group().

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `group_index` | `Id.AudioSyncGroup` | Обязательный | Групповый индекс для проверки. |

Подсказка имён компилятора — `audio_sync_group_is_paused(sync_group_id)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to check if any audio in a synchronised group is paused. You are required to supply the sync group ID as returned by the function audio_create_sync_group().

`group_index` — The group index to check.

</details>

**Особенности применения**

- Функция принимает синхронизированный идентификатор группы, возвращенный функцией audio_create_sync_group.

[Карточка темы](../Темы/Asset_Management-Audio.md#p-33bc930ba2a9) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Synchronisation/audio_sync_group_is_paused.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Synchronisation/audio_sync_group_is_paused.htm)

## audio_sync_group_is_playing

`audio_sync_group_is_playing(group_index)` → `Bool`

**Статус** — Pure=`true`.

Функция служит для проверки того, работает ли какой-либо звук в синхронизированной группе. Вы обязаны предоставить синхронизированный идентификатор группы, возвращенный функцией audio_create_sync_group().

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `group_index` | `Id.AudioSyncGroup` | Обязательный | Групповый индекс для проверки. |

Подсказка имён компилятора — `audio_sync_group_is_playing(sync_group_id)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to check if any audio in a synchronised group is playing. You are required to supply the sync group ID as returned by the function audio_create_sync_group().

`group_index` — The group index to check.

</details>

[Карточка темы](../Темы/Asset_Management-Audio.md#p-2846a35bd322) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Synchronisation/audio_sync_group_is_playing.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Synchronisation/audio_sync_group_is_playing.htm)

## audio_system_is_available

`audio_system_is_available()` → `Bool`

**Статус** — Pure=`true`.

Эта функция может использоваться для проверки и проверки того, была ли звуковая система инициализирована или же аудиоконтекст работает.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to check and see if the audio system has been initialised, or if the audio context is running.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Для проверки инициализации звуковой системы на HTML5 вы должны вместо этого использовать audio_system_is_initialised. Прежде чем она будет доступна, звуковая система должна быть инициализирована.
- На всех платформах эта функция будет возвращена true сразу же после начала игры, когда звуковой двигатель будет инициализирован, за исключением цели HTML5.

[Карточка темы](../Темы/Asset_Management-Audio.md#p-d3e9884ac1ca) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_system_is_available.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_system_is_available.htm)

## audio_system_is_initialised

`audio_system_is_initialised()` → `Bool`

**Статус** — Pure=`true`.

Эта функция может использоваться для проверки того, был ли звуковой двигатель инициализирован, после чего все звуковые функции могут быть названы как обычно.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to check if the audio engine has been initialised, after which all audio functions can be called normally.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Эта функция отличается от audio_system_is_available, которая отражает способность к воспроизведению звука и зависит от состояния контекста Web Audio. Прежде чем она будет доступна, звуковая система должна быть инициализирована.
- На платформе HTML5 аудиодвигатель может не загрузить игру.
- В начале игры переменная audio_initialised установлена на false в Create году.

[Карточка темы](../Темы/Asset_Management-Audio.md#p-29b25399c536) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_system_is_initialised.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_system_is_initialised.htm)

## audio_throw_on_error

`audio_throw_on_error(enable)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция может использоваться для анализа того, должны ли ошибки, возвращаемые с аудиодвигателя, показывать ошибки в режиме работы, которые прерывают игру.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `enable` | `Bool` | Обязательный | Включить или отключить бросковое покрытие. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to toggle whether errors returned from the audio engine should throw runtime errors which abort the game.

`enable` — Enable or disable throwing.

</details>

**Особенности применения**

- Это отключает аудиофункции, пускающие ошибки.

[Карточка темы](../Темы/Asset_Management-Audio.md#p-4d3f8a71c5bb) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_throw_on_error.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_throw_on_error.htm)

## db_to_lin

`db_to_lin(x)` → `Real`

**Статус** — Pure=`true`.

Преобразование прибыли в децибелы (dB) в линейную прибыль.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `x` | `Real` | Обязательный | Значение для преобразования. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Converts a gain in decibels (dB) to a linear gain.

`x` — The value to convert.

</details>

**Особенности применения**

- ТИП 0dB означает отсутствие изменений в выигрыше (т.е. линейный прирост в 1. Увеличение на 6dB приблизительно соответствует удвоению линейного прироста, т.е. сокращению на 6dB (т.е. увеличению на -6dB) до его сокращения наполовину.
- Изменения в прибыли могут быть выражены в дБ.
- Преобразование прибыли, выраженной в дБ, в линейную прибыль производится по следующей формуле: gain_linear = мощность(10, gain_db/20);

[Карточка темы](../Темы/Asset_Management-Audio.md#p-025e11a4eae4) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/db_to_lin.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/db_to_lin.htm)

## lin_to_db

`lin_to_db(x)` → `Real`

**Статус** — Pure=`true`.

Преобразование линейной прибыли в прибыль в децибелах (dB).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `x` | `Real` | Обязательный | Значение для преобразования. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Converts a linear gain to a gain in decibels (dB).

`x` — The value to convert.

</details>

**Особенности применения**

- Изменения в прибыли могут быть выражены в дБ.
- Преобразование прибыли, выраженной в дБ, в линейную прибыль производится по формуле: gain_db = 20 * log10(gain_linear);

[Карточка темы](../Темы/Asset_Management-Audio.md#p-5de54a8fc340) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/lin_to_db.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/lin_to_db.htm)
