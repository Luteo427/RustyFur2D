# Asset Management / Audio

[Все разделы](../Темы.md)

<a id="p-c9b7ad6e92ac"></a>

## Audio

GameMaker имеет полный звуковой двигатель, основанный на звуковых форматах *.ogg, *.mp3 и *.wav.

Разделы страницы — Using Audio, Playing Sounds, Sound Instances (Voices), Audio Properties, Audio Looping, Audio Effects, Advanced Audio, Audio Emitters and Listeners, Audio Groups, Audio Streams, Sync Groups, Web Audio, Audio Error Handling, Function Reference, Asset Info, Audio Loop Points, Configuration, Debugging, Gain Conversion.

Звук этих типов, добавленный в IDE, может быть использован в вашей игре с помощью аудиофункций, указанных ниже.

Для вещей, более сложных, чем основные звуковые эффекты или игра одной музыки, вы можете сослаться на продвинутые аудио функции, которые позволяют изменить способ воспроизведения звука.

ПРИМЕЧАНИЕ Если вам необходима более сложная аудиообработка для игры, вы можете использовать расширение FMOD.

Audio Playback Entertainment Antertainment for the звук, когда он прекращает играть.

ПРИМЕЧАНИЕ audio_play_sound_at и audio_play_sound_on работает таким же образом, а также возвращает идентификатор звукового объекта, который они создают.

TIP Максимальное число звуковых импульсов/счетов составляет 128 по умолчанию. Это можно изменить с помощью функции audio_channel_num.

ПРИМЕЧАНИЕ Факультативные параметры, которые вы можете перейти на функции audio_play_sound_*, определяют стоимость объекта на уровне случая.

ОКОНЧАТЕЛЬНОЕ ПОЛОЖЕНИЕ петли должно проходить мимо положения запуска цикла. Исключением является значение 0,0 для конца петли, которое обозначает конец звука (т.е. audio_sound_length).

Примечание Аудиоэмиттеры вводят другой уровень для параметров маски для выигрыша, стиля и слушателя.

ПРИМЕЧАНИЕ Все звуки по умолчанию добавляются в аудиогруппу audiogroup_default.

ПРИМЕЧАНИЕ Это событие будет спущено на всех платформах, но на всех, кроме HTML5, оно будет спущено только один раз на Game Start, когда звуковой двигатель будет впервые инициализирован.

ПРИМЕЧАНИЕ Аудиоприемник разный на HTML5, и большинство ошибок просто печатает сообщение в журнал вывода.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio.htm)

<a id="p-4ba410272ac1"></a>

## Audio Buffers

Вы можете использовать аудиобаверы для загрузки, сохранения и манипулирования аудиофайлами в ваших играх. Эти буферы создаются заранее с использованием соответствующих буферных функций, а затем вы можете использовать следующие функции для создания звука для вашего проекта:

Разделы страницы — Audio Buffer Queues, Recording.

Когда вы создаете звук из аудиобабайра, вы создаете не новый звук в памяти, а скорее указываете на положение в буфере, где хранится звук.

Как только вы создадите новый аудиоресурс из буфера, вы можете использовать его идентификатор в любой из обычных звуковых функций, чтобы сыграть его, изменить его выигрыш или поле, сделать паузу и т.д.

ПРИМЕЧАНИЕ буфер, используемый для загрузки звука, может поддерживать только звуки PCM, поэтому форматы, такие как ОВГ, не поддерживаются.

ПРИМЕЧАНИЕ Попытка сыграть пустую очередь с помощью функций audio_play_sound* не будет играть ничего и возвращать индекс звуковых объектов -1. Вы можете указать новые звуковые данные после того, как очередь стала пустой, а затем проиграть новый звук из очереди (создание нового примера звуковых объектов).

ПРИМЕЧАНИЕ Большинство платформ, за исключением HTML5, поддерживают звукозаписи в той или иной форме, но это не означает, что все устройства будут допускать их, даже если платформа это сделает, поэтому вам следует всегда проверять, чтобы функция audio_get_recorder_count() возвращала значение больше 0 для проверки наличия записывающих устройств до использования остальных функций записи.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Buffers/Audio_Buffers.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Buffers/Audio_Buffers.htm)

<a id="p-28ee6a1d1256"></a>

## audio_create_buffer_sound

С помощью функции можно создать новый звук из содержимого буфера.

[Сигнатура и параметры audio_create_buffer_sound](../API/Asset_Management-Audio.md#audio_create_buffer_sound)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Buffers/audio_create_buffer_sound.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Buffers/audio_create_buffer_sound.htm)

<a id="p-8898a20a45a4"></a>

## audio_create_play_queue

Эта функция готовит буферную очередь для звука. Вы проходите формат данных (в настоящее время поддерживается только buffer_u8 или buffer_s16), скорость выборки (которая может составлять от 1 000 Гц до 48000 Гц) и каналы, которые требуется звук от одной из перечисленных ниже констант:

[Сигнатура и параметры audio_create_play_queue](../API/Asset_Management-Audio.md#audio_create_play_queue)

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| audio_mono | — | Моно (один канал) аудио. |
| audio_stereo | — | Стерео (двойной канал) аудио. |
| audio_3d | — | 3D (5.1) звук. |
| queueFormat | Buffer Data Type Constant | Формат буферных данных для использования (buffer_u8 или buffer_s16). |
| queueRate | Real | Скорость отбора данных в очереди буфера. |
| queueChannels | Audio Channel Constant | Каналы, используемые из одной из перечисленных выше констант. |

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Buffers/audio_create_play_queue.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Buffers/audio_create_play_queue.htm)

<a id="p-7df16ca16ed4"></a>

## audio_free_buffer_sound

С помощью функции можно освободить значение указателя, связанное с идентификатором звука. Свободные звуки не будут доступны для воспроизведения, и если проигрывают несколько объектов, то все они будут остановлены.

[Сигнатура и параметры audio_free_buffer_sound](../API/Asset_Management-Audio.md#audio_free_buffer_sound)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Buffers/audio_free_buffer_sound.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Buffers/audio_free_buffer_sound.htm)

<a id="p-70a092499e6c"></a>

## audio_free_play_queue

Эта функция используется для высвобождения памяти, связанной с данной звуковой очередью. Индекс очереди является значением, возвращаемым при создании очереди с использованием функции audio_create_play_queue(), и эту функцию следует называть, когда очередь больше не требуется для предотвращения утечки памяти.

[Сигнатура и параметры audio_free_play_queue](../API/Asset_Management-Audio.md#audio_free_play_queue)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Buffers/audio_free_play_queue.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Buffers/audio_free_play_queue.htm)

<a id="p-1e0c06accce6"></a>

## audio_get_recorder_count

Эта функция вернет количество аудиозаписывающих источников (таких как микрофоны и т.д.), доступных для вашей игры. Таким образом, если вы имеете обратный показатель, например, четыре, то вы будете иметь аудиоввод на источники 0, 1, 2 и 3, при этом одним из этих значений является значение, которое вы используете для начала записи с использования функции audio_start_recording().

[Сигнатура и параметры audio_get_recorder_count](../API/Asset_Management-Audio.md#audio_get_recorder_count)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Buffers/audio_get_recorder_count.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Buffers/audio_get_recorder_count.htm)

<a id="p-eae308429cd3"></a>

## audio_get_recorder_info

Эта функция возвращает DS Карту с информацией об источнике данных. Вы можете узнать, сколько источников записи имеется в наличии с помощью функции audio_get_recorder_count(), и карта возвращена будет содержать следующие пары ключей/значений:

[Сигнатура и параметры audio_get_recorder_info](../API/Asset_Management-Audio.md#audio_get_recorder_info)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Buffers/audio_get_recorder_info.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Buffers/audio_get_recorder_info.htm)

<a id="p-5440b7467835"></a>

## audio_queue_sound

Эта функция будет добавлять данные из буфера в звуковую очередь, которую вы ранее создали с помощью функции audio_create_play_queue(). Вы указываете индекс очереди для добавления, и идентификатор буфера для получения данных из буфера, а также положение (оффсет) в буфере и число байтов для добавления.

[Сигнатура и параметры audio_queue_sound](../API/Asset_Management-Audio.md#audio_queue_sound)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Buffers/audio_queue_sound.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Buffers/audio_queue_sound.htm)

<a id="p-420c5574c134"></a>

## audio_start_recording

Эта функция начнёт записывать аудио с индикированного источника записи. Вы можете получить число источников записи с помощью функции audio_get_recorder_count() и использовать индексы звукозаписи от 0 до 1.

[Сигнатура и параметры audio_start_recording](../API/Asset_Management-Audio.md#audio_start_recording)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Buffers/audio_start_recording.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Buffers/audio_start_recording.htm)

<a id="p-c0f5a0aae21f"></a>

## audio_stop_recording

Эта функция прекратит запись на данном канале записи (индекс канала возвращается, когда вы звоните в функцию audio_start_recording()). Когда вы прервёте запись, для данного канала звукозаписи не будет запущено никаких дополнительных событий, поэтому вы обычно используете эту функцию в реальном асинхронном событии для обеспечения того, чтобы вы зафиксировали все данные.

[Сигнатура и параметры audio_stop_recording](../API/Asset_Management-Audio.md#audio_stop_recording)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Buffers/audio_stop_recording.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Buffers/audio_stop_recording.htm)

<a id="p-86ee272dbf7b"></a>

## AudioBus Struct

AudioBus Struct struct хранит информацию о аудиоавтобусе в GameMaker году и используется для доступа к нему.

Разделы страницы — Struct Members.

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| bypass | Boolean | Должен ли автобус быть объездным. |
| gain | Real | Накопление на выходе автобуса (0-1). |
| effects | Array of AudioEffect Struct structs | Это позволяет получить доступ к аудиоэффектам автобуса. |

Аудиовизуальный автобус — это то, что использует GameMaker для обработки звука, который он играет.

Главный аудиоавтобус всегда существует и может быть доступен через встроенный в struct audio_bus_main.

Это встроенная в struct, и как таковая GameMaker имеет больший контроль над своим содержанием. Это означает, что он может содержать некоторые дополнительные, недоступные переменные, созданные GameMaker, и некоторые значения могут меняться автоматически, если будут присваиваться недействительные значения.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Effects/AudioBus.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Effects/AudioBus.htm)

<a id="p-751b41abe043"></a>

## AudioEffect Struct

AudioEfect struct хранит параметры, используемые звуковым эффектом. Вы можете изменить эти значения для корректировки эффекта в реальном времени.

Разделы страницы — Reverb (AudioEffectType.Reverb1), Delay (AudioEffectType.Delay), Distortion (AudioEffectType.Bitcrusher), LPF (AudioEffectType.LPF2), HPF (AudioEffectType.HPF2), Gain (AudioEffectType.Gain), Tremolo (AudioEffectType.Tremolo), EQ (AudioEffectType.EQ), PeakEQ (AudioEffectType.PeakEQ), HiShelf (AudioEffectType.HiShelf), LoShelf (AudioEffectType.LoShelf), Compressor (AudioEffectType.Compressor).

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| type | AudioEffectType Enum | Только считываемое имущество, которое хранит тип звукового эффекта, хранящийся в этом struct. |
| bypass | Boolean | Следует ли обойти эффект (не порицать). |
| size | Real | Размер пространства [дальность: 0,0-1,0]. |
| damp | Real | Количество, которое следует уменьшить на более высоких частотах [диапазон: 0,0-1.0]. |
| mix | Real | Доля первоначального/измененного сигнала в выходном потоке [диапазон: 0,0-1,0]. |
| type | AudioEffectType Enum | Только считываемое имущество, которое хранит тип звукового эффекта, хранящийся в этом struct. |
| bypass | Boolean | Следует ли обойти эффект (не порицать). |
| time | Real | Длина задержки (в секундах). |
| feedback | Real | Доля задерживаемого сигнала, подаваемого обратно в запорную линию [диапазон: 0,0-1.0]. |
| mix | Real | Доля первоначального/задержанного сигнала в выходном потоке [диапазон: 0,0-1.0]. |
| type | AudioEffectType Enum | Только считываемое имущество, которое хранит тип звукового эффекта, хранящийся в этом struct. |
| bypass | Boolean | Следует ли обойти эффект (не порицать). |
| gain | Real | Вводное увеличение вписывается в эффект. |
| factor | Real | Коэффициент, по которому производится понижение первоначального сигнала [диапазон: 0,0-100,0]. |
| resolution | Real | Глубина бита, на которой вновь отбирается сигнал [диапазон: 1.0 - 16.0]. |
| mix | Real | Доля первоначального/деформированного сигнала в выходном потоке [диапазон: 0,0-1.0]. |
| type | AudioEffectType Enum | Только считываемое имущество, которое хранит тип звукового эффекта, хранящийся в этом struct. |
| bypass | Boolean | Следует ли обойти эффект (не порицать). |
| cutoff | Real | Частота отсечения фильтра. |
| q | Real | Коэффициент качества фильтра [ассортимент: 1,0 - 100,0]. |
| type | AudioEffectType Enum | Только считываемое имущество, которое хранит тип звукового эффекта, хранящийся в этом struct. |
| bypass | Boolean | Следует ли обойти эффект (не порицать). |
| cutoff | Real | Частота отсечения фильтра. |
| q | Real | Коэффициент качества фильтра [ассортимент: 1,0 - 100,0]. |
| type | AudioEffectType Enum | Только считываемое имущество, которое хранит тип звукового эффекта, хранящийся в этом struct. |
| bypass | Boolean | Следует ли обойти эффект (не порицать). |
| gain | Real | Накопление в входном сигнале. |
| type | AudioEffectType Enum | Только считываемое имущество, которое хранит тип звукового эффекта, хранящийся в этом struct. |
| bypass | Boolean | Следует ли обойти эффект (не порицать). |
| rate | Real | Частота модуляции LFO увеличения (0,0-20,0 Гц) |
| intensity | Real | Доля входного сигнала, который должен быть модуляторирован LFO (0,0-1.0). |
| offset | Real | Доля периода волны, в течение которого LFO правого канала должен быть выведен из левого канала (0,0-1.0) при значении 0,0 и 1,0 совпадающие волны левостороннего и правого канала (поскольку форма является периодической, т.е. повторяется) |
| shape | AudioLFOType Enum | Форма волны, которую должен вывести LFO. |
| type | AudioEffectType Enum | Только считываемое имущество, которое хранит тип звукового эффекта, хранящийся в этом struct. |
| bypass | Boolean | Следует ли обойти эффект (не порицать). |
| locut | AudioEffect Struct | Фильтр типа AudioEfect Type.HPF2. |
| loshelf | AudioEffect Struct | Фильтр типа AudioEfect Type.LoShelf. |
| eq1 | AudioEffect Struct | Фильтр типа AudioEfect Type.PeakEQ. |
| eq2 | AudioEffect Struct | Фильтр типа AudioEfect Type.PeakEQ. |
| eq3 | AudioEffect Struct | Фильтр типа AudioEfect Type.PeakEQ. |
| eq4 | AudioEffect Struct | Фильтр типа AudioEfect Type.PeakEQ. |
| hishelf | AudioEffect Struct | Фильтр типа AudioEfect Type.HiShelf. |
| hicut | AudioEffect Struct | Фильтр типа AudioEfect Type.LPF2. |
| type | AudioEffectType Enum | Только считываемое имущество, которое хранит тип звукового эффекта, хранящийся в этом struct. |
| bypass | Boolean | Следует ли обойти эффект (не порицать). |
| freq | Real | Частота (в Гц) фильтра [ассортимент: 10-20 000]*. |
| q | Real | Коэффициент качества фильтра [ассортимент: 1,0 - 100,0]. |
| gain | Real | Линейное увеличение было применено к центральной частоте [ассортимент: 0,0-дюймовый диапазон]. |
| type | AudioEffectType Enum | Только считываемое имущество, которое хранит тип звукового эффекта, хранящийся в этом struct. |
| bypass | Boolean | Следует ли обойти эффект (не порицать). |
| freq | Real | Частота (в Гц) фильтра [ассортимент: 10-20 000]*. |
| q | Real | Коэффициент качества фильтра [ассортимент: 1,0 - 100,0]. |
| gain | Real | Линейное увеличение было применено к частотам на полке [диапазон 0,0 - инф]. |
| type | AudioEffectType Enum | Только считываемое имущество, которое хранит тип звукового эффекта, хранящийся в этом struct. |
| bypass | Boolean | Следует ли обойти эффект (не порицать). |
| freq | Real | Частота (в Гц) фильтра [ассортимент: 10-20 000]*. |
| q | Real | Коэффициент качества фильтра [ассортимент: 1,0 - 100,0]. |
| gain | Real | Линейное увеличение было применено к частотам на полке [диапазон 0,0 - инф]. |
| type | AudioEffectType Enum | Только считываемое имущество, которое хранит тип звукового эффекта, хранящийся в этом struct. |
| bypass | Boolean | Следует ли обойти эффект (не порицать). |
| ingain | Real | Скалярный эффект, нанесенный входному сигналу [диапазон: 0 - inf]. |
| threshold | Real | Уровень амплитудности, выше которого компрессор начнет набирать темпы [диапазон: 0,001-1]. |
| ratio | Real | Коэффициент, на который уменьшается звук, превышающий пороговое значение [диапазон: 1 - дюйм). |
| attack | Real | Реакция компрессора (в секундах) на сжатие звука выше порогового значения [диапазон: 0,001 - 0,1]. |
| release | Real | Реагирование компрессора (в секундах) при прекращении сжатия звука ниже порогового значения [диапазон: 0,01-1]. |
| outgain | Real | Скалярный эффект, нанесенный выходному сигналу [диапазон: 0 - inf]. |

Этот struct должен быть создан с использованием функции audio_effect_create.

Все строки такого типа имеют тип и объездное устройство.

Это встроенная в struct, и как таковая GameMaker имеет больший контроль над своим содержанием. Это означает, что он может содержать некоторые дополнительные, недоступные переменные, созданные GameMaker, и некоторые значения могут меняться автоматически, если будут присваиваться недействительные значения.

Примечание Все параметры выигрыша представляют собой линейную прибыль и диапазон от 0 до бесконечности; значения от 0 до 1 указывают на уменьшение прибыли, значения от 1 до бесконечности - на увеличение. Они могут быть преобразованы в дБ и обратно с использованием lin_to_db и db_to_lin.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Effects/AudioEffect.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Effects/AudioEffect.htm)

<a id="p-f0aaa1bb005e"></a>

## AudioEffectType Enum

Это один из встроенных энумов, которые предоставляет GameMaker. Передайте значение от этого нума до audio_effect_create для определения типа звукового эффекта, который вы хотите создать.

Разделы страницы — AudioEffectType.Bitcrusher, AudioEffectType.Delay, AudioEffectType.Gain, AudioEffectType.HPF2, AudioEffectType.LPF2, AudioEffectType.Reverb1, AudioEffectType.Tremolo, AudioEffectType.EQ, AudioEffectType.PeakEQ, AudioEffectType.HiShelf, AudioEffectType.LoShelf, AudioEffectType.Compressor.

Ниже приводится список аудиоэффектов, которые можно выбрать.

Это эффект сухого куса, чтобы создать искажение.

:: сокращение скорости отбора проб · уменьшение разрешения

Используйте db_to_lin и lin_to_db для перерасчета между линейными прибылью и выгодами, выраженными в децибелах (dB).

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Effects/AudioEffectType.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Effects/AudioEffectType.htm)

<a id="p-9d184475fcc7"></a>

## AudioLFOType Enum

Этот встроенный энум содержит возможные типы LFO, которые можно выбрать при использовании аудиоэффекта, модуляемого LFO.

Разделы страницы — AudioLFOType.InvSawtooth, AudioLFOType.Sawtooth, AudioLFOType.Sine, AudioLFOType.Square, AudioLFOType.Triangle.

LFO означает осцилляцию низкой степени Frequence.

В аудиообработке используется LFO для модуляции параметров аудиоэффекта по ставкам (в отличие от ставок игровой системы)

Вы можете сделать это самостоятельно с помощью кода, например, изменить значение звукового объекта, но это произойдет только столько раз в секунду, сколько вы установили скорость игры (см. game_set_speed).

LFO выпускает сигнал с низкой частотой (0-20Hz), но рассчитывает/обновляет значение с высокой частотой (частота звука, например 44100 или 48000).

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Effects/AudioLFOType.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Effects/AudioLFOType.htm)

<a id="p-434e30d626fa"></a>

## Audio Effects

GameMaker предлагает набор звуковых эффектов, таких, как реверб, задержка, биточиститель, параметрический EQ и т.д.

Разделы страницы — Setting Up Audio Effects, Audio Buses, Adding effects to the main bus, Bypassing Effects, Applying Effects To Audio Emitters, Multiple Assignment of Audio Effects, Platform Limitations, Code Reference.

Звуки всегда играют через "автобусы".

Последствия для автобусов.

Аудиоэффекты обрабатываются в автобусе.

ПРИМЕЧАНИЕ Звуковой автобус может иметь максимум 8 эффектов, отнесенных к диапазону эффекта. Для удаления эффекта установить срез на undefined.

ПРИМЕЧАНИЕ, поскольку эффект обрабатывается с момента его назначения, хорошая практика - сначала установить параметры эффекта и только затем присвоить эффект массиву эффектов. Это позволит убедиться, что не происходит перехода от эффекта к звуковому эффекту.

ПРИМЕЧАНИЕ, как уже упоминалось выше, звук может обрабатываться только в автобусе, отличном от основного автобуса, с использованием его на излучателе (используя audio_play_sound_on).

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Effects/Audio_Effects.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Effects/Audio_Effects.htm)

<a id="p-fc1b5f2e1af3"></a>

## audio_bus_clear_emitters

Эта функция очищает список всех аудиоизлучателей данного автобуса и перенаправляет их на основной автобус.

[Сигнатура и параметры audio_bus_clear_emitters](../API/Asset_Management-Audio.md#audio_bus_clear_emitters)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Effects/audio_bus_clear_emitters.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Effects/audio_bus_clear_emitters.htm)

<a id="p-80e5ece69212"></a>

## audio_bus_create

Эта функция создает новый аудиоавтобус и возвращает строку AudioBus, через которую вы можете получить доступ и модифицировать его.

[Сигнатура и параметры audio_bus_create](../API/Asset_Management-Audio.md#audio_bus_create)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Effects/audio_bus_create.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Effects/audio_bus_create.htm)

<a id="p-e7f176500b2e"></a>

## audio_bus_get_emitters

Эта функция возвращает набор аудиоэмиттеров, которые подключены к данной AudioBus Struct.

[Сигнатура и параметры audio_bus_get_emitters](../API/Asset_Management-Audio.md#audio_bus_get_emitters)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Effects/audio_bus_get_emitters.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Effects/audio_bus_get_emitters.htm)

<a id="p-89c9416b8104"></a>

## audio_bus_main

Этот встроенный автобус struct представляет собой основной аудиоавтобус, используемый в GameMaker году.

Главный автобус представляет собой основную смесь звука GameMaker, которая представляет собой комбинацию всех ныне активных источников звука после их обработки (для применения эффекта, определения местоположения, доплеровского эффекта и т.д.) и всех источников.

Любой звуковой эффект, который вы используете на основном автобусе, будет услышан по всем звукам, поскольку все автобусы направляются к этому.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Effects/audio_bus_main.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Effects/audio_bus_main.htm)

<a id="p-6cee5ba0de8d"></a>

## audio_effect_create

Эта функция создает новый звуковой эффект и возвращает строку AudioEfect, через которую вы можете получить доступ и модифицировать его. В качестве альтернативы, вы можете перейти на функцию struct для немедленной инициализации параметров эффекта.

[Сигнатура и параметры audio_effect_create](../API/Asset_Management-Audio.md#audio_effect_create)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Effects/audio_effect_create.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Effects/audio_effect_create.htm)

<a id="p-fa35e8100429"></a>

## Audio Emitters

Аудиоизлучатели обеспечивают большую гибкость звукового двигателя GameMaker, и они позволяют вам добавлять эффекты в реальном времени к вашим звуковым активам, как, например, вариации стиля и допплера, а также способность позиционировать ваши звуки в пределах 3D аудиопространства и давать им реалистичные эффекты движения. Все эти функции влияют на положение слушателя в звуковой среде, и поэтому вы будете использовать предоставленные функции для изменения положения, скорости и ориентации слушателя (см. - Audio Screeners).

Разделы страницы — Using audio emitters and listeners, Setting a falloff model, Updating the listener, Playing sounds, Adding an emitter, Updating an emitter, Audio emitters created by GameMaker, Playing sounds on an emitter, Keeping track of playing sound instances, Additional listeners, Functions.

Объединяя аудиоизлучателей и слушателей, вы можете создать богатую, живую среду.

Первое, что нужно делать при работе с звуковыми излучателями (и с звуками, проигранными с использованием audio_play_sound_at в ином положении, чем (0, 0, 0)) это установить офсетную модель с использованием audio_falloff_set_model().

Это не обязательно, чтобы вы установили это, но если вы не назовете эту функцию, использованная модель будет по умолчанию audio_falloff_none.

ПРИМЕЧАНИЕ, если вы хотите убедиться, что звуки больше не могут быть услышаны за пределами максимального расстояния, вам следует установить одну из моделей офсета, которая заканчивается в масштабе.

ПРИМЕЧАНИЕ Скорость звукового излучателя выражается в пикселях на ступень.

ВАЖНИЙ звук, который "играет" не обязательно означает, что он будет услышан слушателем. Звуки, которые прекратили играть, которые слишком далеки от слушателя или у которых есть набор выигрыша, который слишком низок (или которые играют на эмиттере, у которого есть набор выигрыша, который слишком мал), не будут звуком.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Emitters/Audio_Emitters.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Emitters/Audio_Emitters.htm)

<a id="p-51819a3165ac"></a>

## audio_emitter_bus

Эта функция соединяет звукоизлучатель с автобусом.

[Сигнатура и параметры audio_emitter_bus](../API/Asset_Management-Audio.md#audio_emitter_bus)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Emitters/audio_emitter_bus.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Emitters/audio_emitter_bus.htm)

<a id="p-fee1762e097c"></a>

## audio_emitter_create

Эта функция создает новый звукоизлучатель и возвращает индекс для него. Этот индекс должен храниться в переменной для всех дополнительных функций, которые связаны с этим излучателем, а затем, когда он больше не нужен, его следует удалить из памяти с помощью функции audio_emitter_free() для предотвращения утечки памяти, которая в конечном итоге может разрушить вашу игру.

[Сигнатура и параметры audio_emitter_create](../API/Asset_Management-Audio.md#audio_emitter_create)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Emitters/audio_emitter_create.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Emitters/audio_emitter_create.htm)

<a id="p-991a195d2739"></a>

## audio_emitter_exists

Эта функция возвращает, существует ли аудиоизлучатель (верный) или нет (ложный). Обратите внимание, что если указатель, который вы ищете, не был инициализирован ранее, эта функция вызовет ошибку, поскольку она ищет несуществующие индексы.

[Сигнатура и параметры audio_emitter_exists](../API/Asset_Management-Audio.md#audio_emitter_exists)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Emitters/audio_emitter_exists.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Emitters/audio_emitter_exists.htm)

<a id="p-ef2a663e7abc"></a>

## audio_emitter_falloff

С помощью функции можно установить расстояние падения для эмиттера. Это расстояние от слушателя, должно быть до того, как звук будет "отклонен" до объема 0.

[Сигнатура и параметры audio_emitter_falloff](../API/Asset_Management-Audio.md#audio_emitter_falloff)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Emitters/audio_emitter_falloff.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Emitters/audio_emitter_falloff.htm)

<a id="p-acdff3b534c3"></a>

## audio_emitter_free

С помощью функции можно удалить данный эмиттер из памяти. Это должно делаться всегда, когда излучатель не будет использоваться дальше в комнате или в игре, т.е. в Clean Up случае объекта или в Room End событии, иначе вы можете закончить с утечкой памяти, которая замедлит вашу игру и в конечном итоге разрушит ее.

[Сигнатура и параметры audio_emitter_free](../API/Asset_Management-Audio.md#audio_emitter_free)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Emitters/audio_emitter_free.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Emitters/audio_emitter_free.htm)

<a id="p-e4d3ff7c7886"></a>

## audio_emitter_gain

Эта функция устанавливает максимальную прибыль (объем) для эмиттера. Вы можете упустить ее в течение определенного периода времени, пройдя аргумент времени.

[Сигнатура и параметры audio_emitter_gain](../API/Asset_Management-Audio.md#audio_emitter_gain)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Emitters/audio_emitter_gain.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Emitters/audio_emitter_gain.htm)

<a id="p-e5a46bdb1c1e"></a>

## audio_emitter_get_bus

Эта функция возвращает автобус, к которому подключен звукоизлучатель.

[Сигнатура и параметры audio_emitter_get_bus](../API/Asset_Management-Audio.md#audio_emitter_get_bus)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Emitters/audio_emitter_get_bus.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Emitters/audio_emitter_get_bus.htm)

<a id="p-e00208e5babb"></a>

## audio_emitter_get_gain

Эта функция возвращает текущий выигрыш (объем), установленный для данного звукового излучателя, обычно между 0 и 1, где 0 - тихий и 1 - полный объем. Обратите внимание, что на некоторых платформах вы можете получить прибыль больше 1, хотя значение 1 считается "полным объемом", и что-либо большее может ввести аудиорезвую.

[Сигнатура и параметры audio_emitter_get_gain](../API/Asset_Management-Audio.md#audio_emitter_get_gain)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Emitters/audio_emitter_get_gain.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Emitters/audio_emitter_get_gain.htm)

<a id="p-7284ee7fb6bd"></a>

## audio_emitter_get_listener_mask

Эта функция возвращает бит-маскированные данные, определяющие, из какого звука должен сниматься излучатель. Дополнительная информация приведена в разделе "Аудиослушатели".

[Сигнатура и параметры audio_emitter_get_listener_mask](../API/Asset_Management-Audio.md#audio_emitter_get_listener_mask)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Emitters/audio_emitter_get_listener_mask.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Emitters/audio_emitter_get_listener_mask.htm)

<a id="p-e83607868229"></a>

## audio_emitter_get_pitch

Эта функция возвращает текущее значение, установленное для данного звукового излучателя.

[Сигнатура и параметры audio_emitter_get_pitch](../API/Asset_Management-Audio.md#audio_emitter_get_pitch)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Emitters/audio_emitter_get_pitch.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Emitters/audio_emitter_get_pitch.htm)

<a id="p-b3e99c96f839"></a>

## audio_emitter_get_vx

Эта функция возвращает текущую скорость по оси x для данного звукового излучателя.

[Сигнатура и параметры audio_emitter_get_vx](../API/Asset_Management-Audio.md#audio_emitter_get_vx)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Emitters/audio_emitter_get_vx.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Emitters/audio_emitter_get_vx.htm)

<a id="p-1d0db0d99d1f"></a>

## audio_emitter_get_vy

Эта функция возвращает текущую скорость по оси y для данного звукового излучателя.

[Сигнатура и параметры audio_emitter_get_vy](../API/Asset_Management-Audio.md#audio_emitter_get_vy)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Emitters/audio_emitter_get_vy.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Emitters/audio_emitter_get_vy.htm)

<a id="p-662eabdd054b"></a>

## audio_emitter_get_vz

Эта функция возвращает текущую скорость по оси z для данного звукового излучателя.

[Сигнатура и параметры audio_emitter_get_vz](../API/Asset_Management-Audio.md#audio_emitter_get_vz)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Emitters/audio_emitter_get_vz.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Emitters/audio_emitter_get_vz.htm)

<a id="p-cc500e8cfcc6"></a>

## audio_emitter_get_x

Эта функция возвращает текущее положение x данного звукового излучателя.

[Сигнатура и параметры audio_emitter_get_x](../API/Asset_Management-Audio.md#audio_emitter_get_x)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Emitters/audio_emitter_get_x.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Emitters/audio_emitter_get_x.htm)

<a id="p-99fa3d66b74f"></a>

## audio_emitter_get_y

Эта функция возвращает текущее положение y данного звукового излучателя.

[Сигнатура и параметры audio_emitter_get_y](../API/Asset_Management-Audio.md#audio_emitter_get_y)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Emitters/audio_emitter_get_y.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Emitters/audio_emitter_get_y.htm)

<a id="p-b7ad9847028a"></a>

## audio_emitter_get_z

Эта функция возвращает текущее положение z данного звукового излучателя.

[Сигнатура и параметры audio_emitter_get_z](../API/Asset_Management-Audio.md#audio_emitter_get_z)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Emitters/audio_emitter_get_z.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Emitters/audio_emitter_get_z.htm)

<a id="p-b7d8be82d5bf"></a>

## audio_emitter_pitch

Эта функция изменяет полей данного эмиттера, влияя на звук, сделанный на этом эмиссии.

[Сигнатура и параметры audio_emitter_pitch](../API/Asset_Management-Audio.md#audio_emitter_pitch)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Emitters/audio_emitter_pitch.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Emitters/audio_emitter_pitch.htm)

<a id="p-6af449e50cfc"></a>

## audio_emitter_position

С помощью функции можно изменить положение звукового излучателя в 3D аудиопространстве. Это положение будет влиять на звук различными способами в зависимости от того, где слушатель расположен в аудиопространстве (по умолчанию находится (0, 0, 0).

[Сигнатура и параметры audio_emitter_position](../API/Asset_Management-Audio.md#audio_emitter_position)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Emitters/audio_emitter_position.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Emitters/audio_emitter_position.htm)

<a id="p-b72c12eaae46"></a>

## audio_emitter_set_listener_mask

Функция служит для установки бит-маски для излучателя, чтобы все звуки, проигрываемые через излучатель, играли только от тех слушателей, которые указаны. Вы можете создать бит-мазку с помощью audio_get_listener_info(), а затем с помощью бит-маски или () для создания заказной маски с теми слушателями, от которых вам требуется звук, и затем применить эту заказную маску к излучателю.

[Сигнатура и параметры audio_emitter_set_listener_mask](../API/Asset_Management-Audio.md#audio_emitter_set_listener_mask)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Emitters/audio_emitter_set_listener_mask.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Emitters/audio_emitter_set_listener_mask.htm)

<a id="p-1dae2f6e9226"></a>

## audio_emitter_velocity

Эта функция может использоваться для получения эффектов излучателя Доплера и имитации звукового движения на основе вектора, который определяется по данному относительному положению x, y и z. Если сам эмиттер никогда не будет перемещаться, вам обычно не нужно будет устанавливать эти значения, но, например, если вы делаете игру с прокручивающими стрелками, где враги приходят справа и сворачивает слева, вы установите скорость (скорость, 0, 0) в случае создания врага (и обновляете эмиттер каждого объекта в ступенях с использованием audio_emitter_position()), чтобы дать любые звуки, излучаемые противником объектом, обозначают правильный Доплер при прохождении ими курса объекта игрока (который, в свою очередь, использует функцию audio_listener_position() для установки который слушает верное положение.

[Сигнатура и параметры audio_emitter_velocity](../API/Asset_Management-Audio.md#audio_emitter_velocity)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Emitters/audio_emitter_velocity.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Emitters/audio_emitter_velocity.htm)

<a id="p-9a963b33b052"></a>

## audio_play_sound_on

Эта функция играет любой звуковой актив через эмиттер, с любыми изменениями в выигрыше, положении, положении, скорости излучателя, влияющими на то, как пользователь слышит последний звук, который он проигрывает.

[Сигнатура и параметры audio_play_sound_on](../API/Asset_Management-Audio.md#audio_play_sound_on)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Emitters/audio_play_sound_on.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Emitters/audio_play_sound_on.htm)

<a id="p-27acf883d84e"></a>

## Audio Groups

Ваши аудиоматериалы могут быть сгруппированы из IDE, чтобы их можно было загружать и разгружать в память, как того требует ваша игра.

Разделы страницы — Function Reference, Group Info, Loading, Playing Sounds, Audio Properties.

Вы можете создать эти аудиогруппы из окна Audio Group, которое можно открыть из меню Инструментов в верхней части IDE, и вы можете назначить свои аудиоматериалы конкретной группе из окна Sound Свойства.

Каждая аудиогруппа имеет свою собственную выгоду.

ПРИМЕЧАНИЕ Все аудиогруппы могут быть доступны в коде через константу, которую GameMaker определяет для каждой группы. По умолчанию звуковая группа audiogroup_default.

ПРИМЕЧАНИЕ Пытаясь проиграть звук с помощью функций audio_play_sound* от аудиогруппы, которая не загружена, ничего не проигрывает и возвращает индекс звуковых объектов -1. Сообщение об ошибке также выводит на консоль.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Groups/Audio_Groups.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Groups/Audio_Groups.htm)

<a id="p-4f905dd0cf6c"></a>

## audio_group_get_assets

Эта функция возвращает массив, содержащий звуковые идентификаторы, принадлежащие аудиогруппе с указанным идентификатором.

[Сигнатура и параметры audio_group_get_assets](../API/Asset_Management-Audio.md#audio_group_get_assets)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Groups/audio_group_get_assets.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Groups/audio_group_get_assets.htm)

<a id="p-c2b89c3ac782"></a>

## audio_group_get_gain

Эта функция возвращает прибыль аудиогруппы с данным идентификатором.

[Сигнатура и параметры audio_group_get_gain](../API/Asset_Management-Audio.md#audio_group_get_gain)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Groups/audio_group_get_gain.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Groups/audio_group_get_gain.htm)

<a id="p-8ff0740bb2cb"></a>

## audio_group_is_loaded

Эта функция будет проверять конкретную аудиогруппу, чтобы проверить, загружена ли она в память, готова ли к использованию.

[Сигнатура и параметры audio_group_is_loaded](../API/Asset_Management-Audio.md#audio_group_is_loaded)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Groups/audio_group_is_loaded.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Groups/audio_group_is_loaded.htm)

<a id="p-4557d38a10cb"></a>

## audio_group_load

Эта функция загрузит все звуки, которые обозначены как принадлежащие данной аудиогруппе, в память.

[Сигнатура и параметры audio_group_load](../API/Asset_Management-Audio.md#audio_group_load)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Groups/audio_group_load.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Groups/audio_group_load.htm)

<a id="p-24fa68f572ec"></a>

## audio_group_load_progress

Эта функция будет проверять ход загрузки для аудиогруппы и возвращать (ближайшее) значение в диапазоне 0 - 100.

[Сигнатура и параметры audio_group_load_progress](../API/Asset_Management-Audio.md#audio_group_load_progress)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Groups/audio_group_load_progress.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Groups/audio_group_load_progress.htm)

<a id="p-2aea0cdb84cf"></a>

## audio_group_name

Эта функция возвращает строку, содержащую название данной аудиогруппы для показа или проверки.

[Сигнатура и параметры audio_group_name](../API/Asset_Management-Audio.md#audio_group_name)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Groups/audio_group_name.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Groups/audio_group_name.htm)

<a id="p-ce83d7c8a7bb"></a>

## audio_group_set_gain

С этой функцией можно упустить группу звуков в течение определенного периода времени или же ее можно использовать для мгновенного нарастания группы.

[Сигнатура и параметры audio_group_set_gain](../API/Asset_Management-Audio.md#audio_group_set_gain)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Groups/audio_group_set_gain.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Groups/audio_group_set_gain.htm)

<a id="p-c037fc47ddb5"></a>

## audio_group_stop_all

Эта функция остановит все звуки от данной аудиогруппы, которая в настоящее время играет.

[Сигнатура и параметры audio_group_stop_all](../API/Asset_Management-Audio.md#audio_group_stop_all)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Groups/audio_group_stop_all.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Groups/audio_group_stop_all.htm)

<a id="p-266877087368"></a>

## audio_group_unload

Эта функция разгрузит все звуки, которые обозначены как принадлежащие данной звуковой группе.

[Сигнатура и параметры audio_group_unload](../API/Asset_Management-Audio.md#audio_group_unload)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Groups/audio_group_unload.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Groups/audio_group_unload.htm)

<a id="p-d6b3fe910584"></a>

## audio_sound_get_audio_group

Эта функция возвращает ID аудио-группы, к которой принадлежит данный звуковой актив или звуковой объект.

[Сигнатура и параметры audio_sound_get_audio_group](../API/Asset_Management-Audio.md#audio_sound_get_audio_group)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Groups/audio_sound_get_audio_group.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Groups/audio_sound_get_audio_group.htm)

<a id="p-775f4cc34cad"></a>

## audiogroup_default

Это встроенная константа, представляющая по умолчанию аудиогруппу.

Все новые звуковые активы добавляются в эту аудиогруппу по умолчанию, если только вы не создаёте новые и не присвоите звуки одному из этих.

ПРИМЕЧАНИЕ Эта аудиогруппа является специальной аудиогруппой. Любые непереведенные активы в ней гарантированы для загрузки в начале игры.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Groups/audiogroup_default.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Groups/audiogroup_default.htm)

<a id="p-a89ac77ce910"></a>

## Audio Listeners

При рассмотрении сложных аудиосценок может быть полезно определить, где в звуковой среде должен находиться слушатель. При работе с простыми звуковыми функциями обычно не требуется менять слушателя каким-либо образом, однако при использовании излучателей для создания реалистичного звука в 3D-пространстве важно, чтобы слушатель был изменен и переключен правильно, иначе звук будет в неправильном положении для человека, играющего в вашу игру.

По умолчанию, в игре автоматически создан один слушатель, который использует ID 0 (для ссылок на функции слушателя).

Некоторые целевые платформы могут позволить более одного слушателя, каждая из которых соответствует другому выходному устройству, т.е. ваша целевая платформа может позволить двум слушателям: одному для наушников и одному для монитора.

Существуют также функции получения и установки данных маски на отдельных звуках:

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Listeners/Audio_Listeners.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Listeners/Audio_Listeners.htm)

<a id="p-6880d1b4b59c"></a>

## audio_get_listener_count

Некоторые целевые платформы позволяют слушать несколько человек, поэтому важно знать, сколько их будет до изменения или использования различных слушателей. Эта функция повторит количество слушателей.

[Сигнатура и параметры audio_get_listener_count](../API/Asset_Management-Audio.md#audio_get_listener_count)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Listeners/audio_get_listener_count.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Listeners/audio_get_listener_count.htm)

<a id="p-033b5aaf216f"></a>

## audio_get_listener_info

Эта функция создаст карту DS и наполнит ее информацией для данного слушателя.

[Сигнатура и параметры audio_get_listener_info](../API/Asset_Management-Audio.md#audio_get_listener_info)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Listeners/audio_get_listener_info.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Listeners/audio_get_listener_info.htm)

<a id="p-11b07845e4c3"></a>

## audio_get_listener_mask

Эта функция возвращает данные бит-маски, которые определяют текущую по умолчанию (глобальную) маску для аудиослушателей.

[Сигнатура и параметры audio_get_listener_mask](../API/Asset_Management-Audio.md#audio_get_listener_mask)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Listeners/audio_get_listener_mask.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Listeners/audio_get_listener_mask.htm)

<a id="p-36e2d44e6def"></a>

## audio_listener_get_data

Эта функция создаст карту DS и заполнит ее значениями местоположения, скорости и ориентации для данного слушателя. Индекс слушателя по умолчанию равен 0, но вы можете использовать функцию audio_get_listener_info() для получения различных индексов, доступных для целевой платформы.

[Сигнатура и параметры audio_listener_get_data](../API/Asset_Management-Audio.md#audio_listener_get_data)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Listeners/audio_listener_get_data.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Listeners/audio_listener_get_data.htm)

<a id="p-7e85ba12d228"></a>

## audio_listener_orientation

С помощью функции можно изменить ориентацию слушателя в 3D аудиопространстве. Взгляд на направление и вверх основан на векторах, которые вытекают из данного относительного положения x, y и z, и по умолчанию на (0, 0, 1) для вида в направлении и (0, 1, 0) для направления вверх, как показано в приведенной ниже иллюстрации:

[Сигнатура и параметры audio_listener_orientation](../API/Asset_Management-Audio.md#audio_listener_orientation)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Listeners/audio_listener_orientation.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Listeners/audio_listener_orientation.htm)

<a id="p-8201da9b99f6"></a>

## audio_listener_position

С помощью функции можно изменить положение слушателя в 3D аудиопространстве. Пример ниже показывает по умолчанию положение слушателя в звуковом пространстве:

[Сигнатура и параметры audio_listener_position](../API/Asset_Management-Audio.md#audio_listener_position)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Listeners/audio_listener_position.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Listeners/audio_listener_position.htm)

<a id="p-93a33829807e"></a>

## audio_listener_set_orientation

С помощью функции можно изменить ориентацию данного слушателя в пределах 3D аудиопространства. Индекс слушателя по умолчанию равен 0, но вы можете использовать функцию audio_get_listener_info() для получения различных индексов, доступных для целевой платформы.

[Сигнатура и параметры audio_listener_set_orientation](../API/Asset_Management-Audio.md#audio_listener_set_orientation)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Listeners/audio_listener_set_orientation.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Listeners/audio_listener_set_orientation.htm)

<a id="p-a6cc595b3877"></a>

## audio_listener_set_position

С помощью функции можно изменить положение слушателя в 3D аудиопространстве. Индекс слушателя по умолчанию равен 0, но вы можете использовать функцию audio_get_listener_info() для получения различных индексов, доступных для целевой платформы.

[Сигнатура и параметры audio_listener_set_position](../API/Asset_Management-Audio.md#audio_listener_set_position)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Listeners/audio_listener_set_position.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Listeners/audio_listener_set_position.htm)

<a id="p-af951735abf9"></a>

## audio_listener_set_velocity

Функция служит для того, чтобы дать данному слушателю эффект Допплера и имитировать звуковое движение на основе вектора, который выведен из данного относительного положения x, y и z. Индекс слушателя по умолчанию равен 0, но вы можете использовать функцию audio_get_listener_info() для получения различных индексов, доступных для целевой платформы.

[Сигнатура и параметры audio_listener_set_velocity](../API/Asset_Management-Audio.md#audio_listener_set_velocity)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Listeners/audio_listener_set_velocity.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Listeners/audio_listener_set_velocity.htm)

<a id="p-b2c8b9378c5e"></a>

## audio_listener_velocity

Функция служит для того, чтобы дать слушателю эффект Допплера и имитировать звуковое движение на основе вектора, который выведен из данного относительного положения x, y и z. Если сам слушатель не двигается, или движение не является постоянным движением, вам обычно не нужно устанавливать эти значения, но, например, если вы делаете игру с прокрутки, в которой игрок имеет постоянное движение вниз к верху, а враги - постоянное движение сверху вниз, вы установите слушатель и излучатель скорости (для эмиссий вы используете audio_emitter_velocity()) на соответствующие векторы для моделирования правильного эффекта Доплера, когда они движутся мимо примера объекта игрока.

[Сигнатура и параметры audio_listener_velocity](../API/Asset_Management-Audio.md#audio_listener_velocity)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Listeners/audio_listener_velocity.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Listeners/audio_listener_velocity.htm)

<a id="p-77dabfc123b8"></a>

## audio_set_listener_mask

При использовании нескольких слушателей в системе вы можете установить бит-маск для звука и услышать его только от знаменующего слушателя. Однако, вы также можете установить глобальную маску с помощью этой функции, и все звуки, которые обычно играют, будут услышаны от слушателей, помеченных этой маской, без необходимости устанавливать маску для каждого отдельного звука.

[Сигнатура и параметры audio_set_listener_mask](../API/Asset_Management-Audio.md#audio_set_listener_mask)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Listeners/audio_set_listener_mask.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Listeners/audio_set_listener_mask.htm)

<a id="p-ac8c733438eb"></a>

## Audio Loop Points

Аудио-Loop Points позволяет вам петлить часть (или раздел) аудио-позиции.

Разделы страницы — Function Reference, Loop Section, Enabling/Disabling Looping, Intro &amp; Outro, Multiple Loops, Converting from BPM, Limitations.

В то время как вы можете вручную контролировать аудиоплеск с помощью audio_sound_get_track_position и audio_sound_set_track_position, это никогда не будет точным для петли секции, поскольку звук обрабатывается с гораздо более высокой скоростью, например 44100 или 48000 раз в секунду (скорость выборки), что намного больше скорости игры по умолчанию 60.

Используя функции, предусмотренные для аудиопетли, петля осуществляется на аудио-стрит по скорости.

ПРИМЕЧАНИЕ: Вы не можете использовать аудиовизуальные очереди или звуковые синхронизационные группы с функцией звукового петли. Все другие виды аудиоаппаратуры могут использоваться без проблем, включая буферные звуки и потоки.

ПРИМЕЧАНИЕ Когда положение звуковой дорожки достигает конечной точки петли GameMaker, проверяется, следует ли ему вращаться. Если в этот момент состояние петли установлено на true, то звук возвращается в исходное положение петли.

ПРИМЕЧАНИЕ После того, как звук прекратит играть ins_sound, вы больше не будете относиться к действительному случаю звукового объекта, и вам нужно будет сыграть новый с использованием audio_play_sound.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Loop_Points/Audio_Loop_Points.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Loop_Points/Audio_Loop_Points.htm)

<a id="p-3009d628b2e2"></a>

## audio_sound_get_loop

Эта функция возвращает, будет ли воспроизведенный случай звука установлен в петлю.

[Сигнатура и параметры audio_sound_get_loop](../API/Asset_Management-Audio.md#audio_sound_get_loop)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Loop_Points/audio_sound_get_loop.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Loop_Points/audio_sound_get_loop.htm)

<a id="p-5c7d57782441"></a>

## audio_sound_get_loop_end

Эта функция возвращает конец петли в секунды для данного звукового актива или примера звукового объекта.

[Сигнатура и параметры audio_sound_get_loop_end](../API/Asset_Management-Audio.md#audio_sound_get_loop_end)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Loop_Points/audio_sound_get_loop_end.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Loop_Points/audio_sound_get_loop_end.htm)

<a id="p-a519566ac873"></a>

## audio_sound_get_loop_start

Эта функция возвращает точку начала цикла в секунды для данного звукового актива или примера звукового объекта.

[Сигнатура и параметры audio_sound_get_loop_start](../API/Asset_Management-Audio.md#audio_sound_get_loop_start)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Loop_Points/audio_sound_get_loop_start.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Loop_Points/audio_sound_get_loop_start.htm)

<a id="p-2f4ece8d37c7"></a>

## audio_sound_loop

Эта функция позволяет или отключает петлю для проигрывающего случая звука (возвращается любой из audio_play_sound_ функций).

[Сигнатура и параметры audio_sound_loop](../API/Asset_Management-Audio.md#audio_sound_loop)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Loop_Points/audio_sound_loop.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Loop_Points/audio_sound_loop.htm)

<a id="p-1fbdb0ce5a35"></a>

## audio_sound_loop_end

Эта функция устанавливает конец петли в секундах для данного параметра звука или примера звукового объекта. Это должно быть больше, чем точка запуска заданного петли, за исключением того, что это 0, что является концом звука - это означает, что вы можете указать 0 для установки конечной точки петли до конца звука.

[Сигнатура и параметры audio_sound_loop_end](../API/Asset_Management-Audio.md#audio_sound_loop_end)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Loop_Points/audio_sound_loop_end.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Loop_Points/audio_sound_loop_end.htm)

<a id="p-b86ec2e9a10f"></a>

## audio_sound_loop_start

Эта функция устанавливает точку начала цикла в секундах для данного звукового актива или примера звукового объекта.

[Сигнатура и параметры audio_sound_loop_start](../API/Asset_Management-Audio.md#audio_sound_loop_start)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Loop_Points/audio_sound_loop_start.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Loop_Points/audio_sound_loop_start.htm)

<a id="p-ab53ce209fe7"></a>

## Audio Properties Overview

На этой странице дается подробный обзор аудио свойств, которые поддерживает GameMaker, и различных "уровней", на которых вы можете установить/изменить их.

Разделы страницы — Notes, Gain, Pitch.

В таблице ниже перечислены все применимые уровни основных аудио свойств и перечислены функции, которые вы можете использовать для установки и получения каждого из них на каждом уровне.

Это все еще можно изменить позже, позвонив в audio_sound_gain с надежным идентификатором актива в качестве аргумента:

В результате этого для всех звуков установлен нижний предел 1 256 (восьмиоктав).

Звуковые устройства и/или операционные системы иногда могут пытаться изменить амплитуду звука, чтобы защитить пользователя от звуков, которые в противном случае были бы очень громкими, например, путем нормализации звукового потока или выреза амплитуды до 1. Как это удаётся сделать, является специфичной для аудиоприбора или ОС, который обрабатывает звук вашей игры.

Прибыль от активов по умолчанию — это стоимость ползунка "Волм" в "The Sound Editor:

ПРИМЕЧАНИЕ к пункту HTML.5: несжатые звуки и сжатые звуки имеют одинаковый диапазон 1 256-256.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Properties.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Properties.htm)

<a id="p-99f7618443b7"></a>

## Audio Synchronisation

Функции звуковой синхронизации позволяют вам играть несколько звуков, которые начинаются в одно и то же время и остаются синхронизированными (на каждом уровне). Это позволяет вам (например) добавлять различные треки для одной песни и затем исчезать в и из секций, не беспокоясь о том, будет ли между ними какая-либо задержка.

Все звуки в группах синхронизации играют в самом приоритетном порядке.

Для синхронизации аудиотреков существуют следующие функции:

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Synchronisation/Audio_Synchronisation.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Synchronisation/Audio_Synchronisation.htm)

<a id="p-310b00ef3815"></a>

## audio_create_sync_group

Эта функция создает синхронизированную группу и возвращает уникальное ID-значение для нее, которое затем должно быть использовано во всех дальнейших аудиоссылках для этой группы. Если вы хотите, чтобы группа петляла, то проходит в true, в противном случае проходит в false, но заметьте, что если вы хотите, чтобы они вращались, все добавленные дорожки должны быть той же длины.

[Сигнатура и параметры audio_create_sync_group](../API/Asset_Management-Audio.md#audio_create_sync_group)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Synchronisation/audio_create_sync_group.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Synchronisation/audio_create_sync_group.htm)

<a id="p-9d92bb5a0718"></a>

## audio_destroy_sync_group

Аудиосинхронные группы должны быть уничтожены, когда они не используются для высвобождения памяти и звуковых ресурсов, связанных с ними, используя эту функцию. Он принимает индекс группы как обратно, когда группа была создана с помощью функции audio_create_sync_group(), и освобождает все ресурсы, используемые группой.

[Сигнатура и параметры audio_destroy_sync_group](../API/Asset_Management-Audio.md#audio_destroy_sync_group)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Synchronisation/audio_destroy_sync_group.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Synchronisation/audio_destroy_sync_group.htm)

<a id="p-e06f2df857e7"></a>

## audio_pause_sync_group

Данная функция останавливает данную синхронизированную группу, если она играет, а индекс группы является значением, возвращенным при создании группы с использованием функции audio_create_sync_group(). Это не остановит звук, и вызов audio_resume_sync_group(), начнёт играть с того же положения, в котором он был вновь приостановлен.

[Сигнатура и параметры audio_pause_sync_group](../API/Asset_Management-Audio.md#audio_pause_sync_group)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Synchronisation/audio_pause_sync_group.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Synchronisation/audio_pause_sync_group.htm)

<a id="p-82464c2f068e"></a>

## audio_play_in_sync_group

С помощью функции можно присвоить звук ранее созданной синхронизированной группе. Индекс группы является значением, возвращенным при создании группы с использованием функции audio_create_sync_group(), и индекс звука является идентификатором любого звука из Asset Browser.

[Сигнатура и параметры audio_play_in_sync_group](../API/Asset_Management-Audio.md#audio_play_in_sync_group)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Synchronisation/audio_play_in_sync_group.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Synchronisation/audio_play_in_sync_group.htm)

<a id="p-ee2e4e095053"></a>

## audio_resume_sync_group

Эта функция возобновит работу данной синхронизированной группы, если она играет и ранее была приостановлена (используя функцию audio_pause_sync_group). Индекс группы является значением, возвращаемым при создании группы с использованием функции audio_create_sync_group().

[Сигнатура и параметры audio_resume_sync_group](../API/Asset_Management-Audio.md#audio_resume_sync_group)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Synchronisation/audio_resume_sync_group.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Synchronisation/audio_resume_sync_group.htm)

<a id="p-a2f59211c981"></a>

## audio_start_sync_group

С помощью функции можно начать играть ранее созданную синхронизированную группу. Вы должны предоставить индекс группы, который является значением, возвращенным при создании группы с помощью функции audio_create_sync_group().

[Сигнатура и параметры audio_start_sync_group](../API/Asset_Management-Audio.md#audio_start_sync_group)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Synchronisation/audio_start_sync_group.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Synchronisation/audio_start_sync_group.htm)

<a id="p-9436bbcb63ca"></a>

## audio_stop_sync_group

Эта функция останавливает заданную синхронизированную группу, если она играет, при этом индекс группы является значением, возвращенным при создании группы с использованием функции audio_create_sync_group().

[Сигнатура и параметры audio_stop_sync_group](../API/Asset_Management-Audio.md#audio_stop_sync_group)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Synchronisation/audio_stop_sync_group.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Synchronisation/audio_stop_sync_group.htm)

<a id="p-2554825ed0f9"></a>

## audio_sync_group_debug

Эта функция устарела, пожалуйста, используйте вместо нее audio_debug.

[Сигнатура и параметры audio_sync_group_debug](../API/Asset_Management-Audio.md#audio_sync_group_debug)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Synchronisation/audio_sync_group_debug.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Synchronisation/audio_sync_group_debug.htm)

<a id="p-510993c78a7c"></a>

## audio_sync_group_get_track_pos

Эта функция возвращает текущее положение воспроизведения данной синхронизированной группы. Индекс группы - это значение возвращенное, когда вы создали группу с использованием функции audio_create_sync_group(), и обратный показатель - время в секундах, которое играли треки.

[Сигнатура и параметры audio_sync_group_get_track_pos](../API/Asset_Management-Audio.md#audio_sync_group_get_track_pos)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Synchronisation/audio_sync_group_get_track_pos.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Synchronisation/audio_sync_group_get_track_pos.htm)

<a id="p-33bc930ba2a9"></a>

## audio_sync_group_is_paused

Эта функция может использоваться для проверки того, не затормозили ли звук в синхронизированной группе.

[Сигнатура и параметры audio_sync_group_is_paused](../API/Asset_Management-Audio.md#audio_sync_group_is_paused)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Synchronisation/audio_sync_group_is_paused.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Synchronisation/audio_sync_group_is_paused.htm)

<a id="p-2846a35bd322"></a>

## audio_sync_group_is_playing

Функция служит для проверки того, работает ли какой-либо звук в синхронизированной группе. Вы обязаны предоставить синхронизированный идентификатор группы, возвращенный функцией audio_create_sync_group().

[Сигнатура и параметры audio_sync_group_is_playing](../API/Asset_Management-Audio.md#audio_sync_group_is_playing)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Synchronisation/audio_sync_group_is_playing.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/Audio_Synchronisation/audio_sync_group_is_playing.htm)

<a id="p-4c560b982c02"></a>

## audio_channel_num

С помощью функции можно установить количество аудиоканалов, доступных для воспроизведения звука в GameMaker году.

[Сигнатура и параметры audio_channel_num](../API/Asset_Management-Audio.md#audio_channel_num)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_channel_num.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_channel_num.htm)

<a id="p-96df4033db2a"></a>

## audio_create_stream

С помощью функции можно создать новый звук, который затем может быть использован в обычных аудиофункциях для трансляции звука непосредственно из внешнего источника файла ОГГ.

[Сигнатура и параметры audio_create_stream](../API/Asset_Management-Audio.md#audio_create_stream)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_create_stream.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_create_stream.htm)

<a id="p-2a6ed859aa8c"></a>

## audio_debug

Функция служит для отображения отладочной информации о аудиосистеме, при этом true включает ее и false выключает ее.

[Сигнатура и параметры audio_debug](../API/Asset_Management-Audio.md#audio_debug)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_debug.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_debug.htm)

<a id="p-8871ab469786"></a>

## audio_destroy_stream

Эта функция уничтожает ранее созданный аудио поток из памяти. Любые дальнейшие звонки к звуку после его уничтожения будут давать ошибку.

[Сигнатура и параметры audio_destroy_stream](../API/Asset_Management-Audio.md#audio_destroy_stream)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_destroy_stream.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_destroy_stream.htm)

<a id="p-73980cb415b7"></a>

## audio_exists

Эта функция возвращает, существует ли Звуковой актив.

[Сигнатура и параметры audio_exists](../API/Asset_Management-Audio.md#audio_exists)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_exists.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_exists.htm)

<a id="p-74c131ed3e3e"></a>

## audio_falloff_set_model

Эта функция устанавливает аудиомодель, используемую в вашей игре.

[Сигнатура и параметры audio_falloff_set_model](../API/Asset_Management-Audio.md#audio_falloff_set_model)

Разделы страницы — Falloff Models, HTML5 Limitations.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_falloff_set_model.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_falloff_set_model.htm)

<a id="p-c0f2f1192e51"></a>

## audio_get_master_gain

С помощью функции можно получить абсолютное значение для глобального объема всех звуков и музыки для конкретного слушателя.

[Сигнатура и параметры audio_get_master_gain](../API/Asset_Management-Audio.md#audio_get_master_gain)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_get_master_gain.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_get_master_gain.htm)

<a id="p-fea80203c7f0"></a>

## audio_get_name

Эта функция возвращает имя данного аудио актива как строки.

[Сигнатура и параметры audio_get_name](../API/Asset_Management-Audio.md#audio_get_name)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_get_name.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_get_name.htm)

<a id="p-a65663c325c3"></a>

## audio_get_type

Эта функция возвращает тип данного звукового актива, который может быть либо показан по потоку (1), либо в памяти (0).

[Сигнатура и параметры audio_get_type](../API/Asset_Management-Audio.md#audio_get_type)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_get_type.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_get_type.htm)

<a id="p-2b896969dd85"></a>

## audio_is_paused

Эта функция проверяет данный звук, чтобы убедиться, что он в настоящее время приостановлен.

[Сигнатура и параметры audio_is_paused](../API/Asset_Management-Audio.md#audio_is_paused)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_is_paused.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_is_paused.htm)

<a id="p-f56fe1b70733"></a>

## audio_is_playing

Эта функция проверяет данный звук, чтобы проверить, работает ли он в настоящее время.

[Сигнатура и параметры audio_is_playing](../API/Asset_Management-Audio.md#audio_is_playing)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_is_playing.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_is_playing.htm)

<a id="p-5adb423b78e1"></a>

## audio_master_gain

С помощью функции можно установить абсолютную ценность глобального объема всех звуков и музыки.

[Сигнатура и параметры audio_master_gain](../API/Asset_Management-Audio.md#audio_master_gain)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_master_gain.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_master_gain.htm)

<a id="p-ce1f77c922dc"></a>

## audio_pause_all

С помощью функции можно сделать паузу на все звуки, которые сейчас играют.

[Сигнатура и параметры audio_pause_all](../API/Asset_Management-Audio.md#audio_pause_all)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_pause_all.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_pause_all.htm)

<a id="p-098e53cbaa91"></a>

## audio_pause_sound

С помощью функции можно остановиться на любом звуке, который сейчас играет. Звук может быть либо единым объектным примером звука (индекс отдельных проигрываемых звуков может храниться в переменной при использовании функций audio_play_sound() или audio_play_sound_at()), либо звуковым активом, и в этом случае все объектные примеры данного звука будут заблокированы.

[Сигнатура и параметры audio_pause_sound](../API/Asset_Management-Audio.md#audio_pause_sound)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_pause_sound.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_pause_sound.htm)

<a id="p-fb97b7f35a52"></a>

## audio_play_sound

Эта функция играет любую функцию в вашей игре.

[Сигнатура и параметры audio_play_sound](../API/Asset_Management-Audio.md#audio_play_sound)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_play_sound.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_play_sound.htm)

<a id="p-d3609b7a9a70"></a>

## audio_play_sound_at

С помощью функции можно использовать любой звуковой актив в заданном положении в аудиопространстве.

[Сигнатура и параметры audio_play_sound_at](../API/Asset_Management-Audio.md#audio_play_sound_at)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_play_sound_at.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_play_sound_at.htm)

<a id="p-d1ee91945126"></a>

## audio_play_sound_ext

Эта функция играет любой звуковой актив в вашей игре с использованием любого сочетания параметров.

[Сигнатура и параметры audio_play_sound_ext](../API/Asset_Management-Audio.md#audio_play_sound_ext)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_play_sound_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_play_sound_ext.htm)

<a id="p-63d8202114a5"></a>

## audio_resume_all

С помощью функции можно возобновить все звуки, которые были приостановлены ранее.

[Сигнатура и параметры audio_resume_all](../API/Asset_Management-Audio.md#audio_resume_all)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_resume_all.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_resume_all.htm)

<a id="p-a45c0d14cbb6"></a>

## audio_resume_sound

С помощью функции можно возобновить любой звук, который в настоящее время приостановлен (после использования функции audio_pause_sound()).

[Сигнатура и параметры audio_resume_sound](../API/Asset_Management-Audio.md#audio_resume_sound)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_resume_sound.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_resume_sound.htm)

<a id="p-f072c6c5290f"></a>

## audio_set_master_gain

С помощью функции можно установить абсолютную ценность глобального объема всех звуков и музыки для конкретного слушателя.

[Сигнатура и параметры audio_set_master_gain](../API/Asset_Management-Audio.md#audio_set_master_gain)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_set_master_gain.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_set_master_gain.htm)

<a id="p-1a3e4702dd4b"></a>

## audio_sound_gain

С помощью функции можно исчезнуть в течение определенного периода времени или выпустить его, или его можно использовать для мгновенной установки звуковой наживы.

[Сигнатура и параметры audio_sound_gain](../API/Asset_Management-Audio.md#audio_sound_gain)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_sound_gain.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_sound_gain.htm)

<a id="p-57f6a282b056"></a>

## audio_sound_get_asset

Эта функция возвращает Sound Assesset, который был использован для воспроизведения ID данного Sound Object. Звук должен быть активным (т.е. в настоящее время играет) для этой функции, чтобы вернуть правильное значение, иначе он создаст фатальную ошибку.

[Сигнатура и параметры audio_sound_get_asset](../API/Asset_Management-Audio.md#audio_sound_get_asset)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_sound_get_asset.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_sound_get_asset.htm)

<a id="p-dd3ea28c44a3"></a>

## audio_sound_get_gain

Эта функция возвращает текущую прибыльность данного звука.

[Сигнатура и параметры audio_sound_get_gain](../API/Asset_Management-Audio.md#audio_sound_get_gain)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_sound_get_gain.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_sound_get_gain.htm)

<a id="p-1f58fac38385"></a>

## audio_sound_get_listener_mask

Эта функция возвращает бит-маскированные данные, определяющие, с какого звука должны быть воспроизведены звуки.

[Сигнатура и параметры audio_sound_get_listener_mask](../API/Asset_Management-Audio.md#audio_sound_get_listener_mask)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_sound_get_listener_mask.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_sound_get_listener_mask.htm)

<a id="p-5aa8d1e08b94"></a>

## audio_sound_get_pitch

Эта функция может использоваться для получения звука.

[Сигнатура и параметры audio_sound_get_pitch](../API/Asset_Management-Audio.md#audio_sound_get_pitch)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_sound_get_pitch.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_sound_get_pitch.htm)

<a id="p-8cb8a2ab0fd3"></a>

## audio_sound_get_track_position

Эта функция получает положение (в секундах) в звуковом файле для воспроизведения звука.

[Сигнатура и параметры audio_sound_get_track_position](../API/Asset_Management-Audio.md#audio_sound_get_track_position)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_sound_get_track_position.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_sound_get_track_position.htm)

<a id="p-6bbd0d9afd30"></a>

## audio_sound_is_playable

Эта функция может использоваться для проверки возможности использования данного индекса звука в настоящее время.

[Сигнатура и параметры audio_sound_is_playable](../API/Asset_Management-Audio.md#audio_sound_is_playable)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_sound_is_playable.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_sound_is_playable.htm)

<a id="p-fe71744b2228"></a>

## audio_sound_length

Эта функция возвращает длину данного звука в секунды.

[Сигнатура и параметры audio_sound_length](../API/Asset_Management-Audio.md#audio_sound_length)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_sound_length.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_sound_length.htm)

<a id="p-868cd5beae70"></a>

## audio_sound_pitch

Эта функция изменяет поле данного звукового актива или объекта.

[Сигнатура и параметры audio_sound_pitch](../API/Asset_Management-Audio.md#audio_sound_pitch)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_sound_pitch.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_sound_pitch.htm)

<a id="p-b6daab9fcd44"></a>

## audio_sound_set_listener_mask

Эта функция может использоваться для установки бит-маски для звука, с тем чтобы она играла только от тех слушателей, которые указаны.

[Сигнатура и параметры audio_sound_set_listener_mask](../API/Asset_Management-Audio.md#audio_sound_set_listener_mask)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_sound_set_listener_mask.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_sound_set_listener_mask.htm)

<a id="p-75222e40d075"></a>

## audio_sound_set_track_position

Эта функция будет определять положение (в секундах) для данного звукового идентификатора или актива.

[Сигнатура и параметры audio_sound_set_track_position](../API/Asset_Management-Audio.md#audio_sound_set_track_position)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_sound_set_track_position.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_sound_set_track_position.htm)

<a id="p-ac100553e65f"></a>

## audio_stop_all

Эта функция останавливает все звуки, которые в настоящее время играют. Это включает все звуки, которые были приостановлены с использованием audio_pause_sound или audio_pause_all.

[Сигнатура и параметры audio_stop_all](../API/Asset_Management-Audio.md#audio_stop_all)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_stop_all.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_stop_all.htm)

<a id="p-f8d1f3ef7645"></a>

## audio_stop_sound

Эта функция остановит данный звук, если он в настоящее время проигрывается. Это включает все звуки, которые были приостановлены с использованием audio_pause_sound или audio_pause_all.

[Сигнатура и параметры audio_stop_sound](../API/Asset_Management-Audio.md#audio_stop_sound)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_stop_sound.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_stop_sound.htm)

<a id="p-d3e9884ac1ca"></a>

## audio_system_is_available

Эта функция может использоваться для проверки и проверки того, была ли звуковая система инициализирована и аудиоконтекст инициализирован и запущен.

[Сигнатура и параметры audio_system_is_available](../API/Asset_Management-Audio.md#audio_system_is_available)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_system_is_available.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_system_is_available.htm)

<a id="p-29b25399c536"></a>

## audio_system_is_initialised

Эта функция возвращает, инициализирована ли аудиосистема (главный автобус) на HTML5. Для целей, кроме HTML5, эта функция всегда будет возвращена true.

[Сигнатура и параметры audio_system_is_initialised](../API/Asset_Management-Audio.md#audio_system_is_initialised)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_system_is_initialised.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_system_is_initialised.htm)

<a id="p-4d3f8a71c5bb"></a>

## audio_throw_on_error

Данная функция позволяет или отключает аудио-функции, выбрасывающие фатальные ошибки (как описано в Audio Displacement). По умолчанию, кнопка включена и вы можете перейти на эту функцию false, чтобы отключить это поведение и вместо этого сделать такие ошибки распечатать сообщение в журнал вывода.

[Сигнатура и параметры audio_throw_on_error](../API/Asset_Management-Audio.md#audio_throw_on_error)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_throw_on_error.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/audio_throw_on_error.htm)

<a id="p-025e11a4eae4"></a>

## db_to_lin

Эта функция преобразует прибыль, выраженную в децибелах (dB), в линейную прибыль, которая может использоваться с такими функциями, как audio_sound_gain.

[Сигнатура и параметры db_to_lin](../API/Asset_Management-Audio.md#db_to_lin)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/db_to_lin.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/db_to_lin.htm)

<a id="p-5de54a8fc340"></a>

## lin_to_db

Эта функция преобразует линейную прибыль в прибыль, выраженную в децибелах (dB). Вы получаете линейную прибыль от таких функций, как audio_sound_get_gain.

[Сигнатура и параметры lin_to_db](../API/Asset_Management-Audio.md#lin_to_db)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Audio/lin_to_db.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Audio/lin_to_db.htm)
