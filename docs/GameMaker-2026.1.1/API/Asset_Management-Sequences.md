# Asset Management / Sequences

[Алфавитный указатель](../Функции.md)

## sequence_create

`sequence_create()` → `Struct.Sequence`

**Статус** — Pure=`false`.

С помощью функции можно создать новый объект последовательности, в который вы можете добавить дорожки. Функция возвращает struct, к которому вы можете получить доступ для настройки новой последовательности, созданной вами. Затем последовательность объекта struct может быть использована для создания случайных последовательностей последовательности на уровне комнат с использованием функции layer_sequence_create().

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can create a new sequence object which you can then add tracks to. The function returns a struct which you can then access to set up the new sequence you have created. The sequence object struct can then be used to create instances of the sequence on a room layer using the function layer_sequence_create().

</details>

[Карточка темы](../Темы/Asset_Management-Sequences.md#p-80bfd7af2240) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sequences/sequence_create.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sequences/sequence_create.htm)

## sequence_destroy

`sequence_destroy(sequence_struct_or_id)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно уничтожить объект последовательности, который был создан динамическо. Эта функция должна использоваться всякий раз, когда динамическо созданная последовательность больше не требуется для высвобождения связанной с ней памяти.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `sequence_struct_or_id` | `Struct.Sequence` | Обязательный | Объект последовательности struct или идентификатор для уничтожения |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can destroy a sequence object that has been created dynamically. This function should be used whenever a dynamically created sequence is no longer required to free up the memory associated with it.

`sequence_struct_or_id` — The sequence object struct or ID to destroy

</details>

[Карточка темы](../Темы/Asset_Management-Sequences.md#p-7bd16485b804) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sequences/sequence_destroy.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sequences/sequence_destroy.htm)

## sequence_exists

`sequence_exists(sequence_struct_or_id)` → `Bool`

**Статус** — Pure=`true`.

С помощью функции можно проверить, существует ли объект последовательности или нет.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `sequence_struct_or_id` | `Asset.GMSequence,Struct.Sequence` | Обязательный | Объект последовательности struct или ID для проверки |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can check to see if a sequence object exists or not.

`sequence_struct_or_id` — The sequence object struct or ID to check for

</details>

[Карточка темы](../Темы/Asset_Management-Sequences.md#p-0cf0cde8acde) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sequences/sequence_exists.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sequences/sequence_exists.htm)

## sequence_get

`sequence_get(sequence_index)` → `Struct.Sequence`

**Статус** — Pure=`true`.

С помощью функции можно извлечь объект последовательности struct из индекса последовательности активов.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `sequence_index` | `Asset.GMSequence` | Обязательный | Индекс последовательности, определенный в браузере активов. |

Подсказка имён компилятора — `sequence_get(sequence_id)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can retrieve the sequence object struct from a sequence asset index.

`sequence_index` — The sequence index as defined in the asset browser.

</details>

[Карточка темы](../Темы/Asset_Management-Sequences.md#p-5994e9e106af) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sequences/sequence_get.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sequences/sequence_get.htm)

## sequence_get_objects

`sequence_get_objects(sequence_struct_or_id)` → `Array[Asset.GMObject]`

**Статус** — Pure=`true`.

С помощью функции можно получить набор из всех индексов объектов, в которых в рамках данной последовательности создаются объектные примеры.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `sequence_struct_or_id` | `Asset.GMSequence,Struct.Sequence` | Обязательный | Объект последовательности struct или идентификатор для получения объектов. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can retrieve an array of all the object indices that have instances being created within the given sequence.

`sequence_struct_or_id` — The sequence object struct or ID to get the objects from.

</details>

[Карточка темы](../Темы/Asset_Management-Sequences.md#p-432e74067d07) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sequences/sequence_get_objects.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sequences/sequence_get_objects.htm)

## sequence_instance_override_object

`sequence_instance_override_object(sequence_instance_struct, object_id, instance_or_object_id)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно переключить (заменить) все случайные экземпляры объекта, используемые в последовательности с другой. Обратите внимание, что это может быть сделано только в случаях последовательности объекта (а не в последовательности объектов) и должно быть сделано до начала последовательности, иначе это не сработает.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `sequence_instance_struct` | `Struct.Sequence` | Обязательный | Пример последовательности объекта struct для изменения. |
| `object_id` | `Asset.GMObject` | Обязательный | Индекс объекта в рамках последовательности, чтобы отключить. |
| `instance_or_object_id` | `Id.Instance,Asset.GMObject` | Обязательный | Индекс объекта или идентификатор объекта, используемый для изменения последовательности объектов. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can override (replace) all instances of an object used in a sequence with another one. Note that this can only be done on sequence instances (not sequence objects) and must be done before the sequence starts to play, otherwise it won't work.

`sequence_instance_struct` — The sequence instance struct to modify.

`object_id` — The object index of the object within the sequence to override.

`instance_or_object_id` — The object index or instance ID to use to override the sequence objects.

</details>

**Особенности применения**

- Если вы используете эту функцию, используя случай последовательности объекта, который имеет несколько дорожок объекта одного и того же актива, и вы предоставляете идентификатор объекта в качестве третьего аргумента, то только первый экземпляр объекта заменяется данным случаем объекта. Другие дорожки объекта не получат экземпляр объекта.
- ВО ВРЕМЯ, если вы предоставите существующий идентификатор объекта, экземпляр объекта останется на уровне, на котором он уже находится, однако его чертеж будет взят на себя последовательности и будет нарисован на глубине последовательности. Чтобы отключить это и вернуть в него орган управления объектом, установить объектную переменную drawn_by_sequence на false.
- Вы подаете случай последовательности объекта struct (в том виде, в каком он был возвращен, когда в комнате был создан случай последовательности объекта или с использованием одной из функций слоя комнаты - см. элементы последовательности), а также индекс объекта для объекта, который вы хотите отключить (как определено в Asset Browser).

[Карточка темы](../Темы/Asset_Management-Sequences.md#p-66092a8d9a25) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sequences/sequence_instance_override_object.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sequences/sequence_instance_override_object.htm)

## sequence_keyframe_new

`sequence_keyframe_new(type)` → `Struct.Keyframe`

**Статус** — Pure=`true`.

С помощью функции можно создать новую клавиатуру трека struct, поставляющую тип трека, к которому будет применяться клавиатура.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `type` | `Constant.SequenceTrackType` | Обязательный | Тип клавиатуры для создания, константа, перечисленная выше. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can create a new track keyframe struct, supplying the type of track that the keyframe will be applied to.

`type` — The type of keyframe to create, a constant, listed above.

</details>

**Особенности применения**

- Функция возвращает клавиатуру трека struct, которая затем может добавить к ней данные, прежде чем быть отнесена к дорожке struct.

[Карточка темы](../Темы/Asset_Management-Sequences.md#p-fc21866cecae) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sequences/sequence_keyframe_new.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sequences/sequence_keyframe_new.htm)

## sequence_keyframedata_new

`sequence_keyframedata_new(type)` → `Struct`

**Статус** — Pure=`true`.

С помощью функции можно создать новые данные о клавиатуре struct, обеспечивая тип трека, к которому будут применяться данные к клавиатуре.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `type` | `Constant.SequenceTrackType` | Обязательный | Тип данных для создания, константы, перечисленных выше. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can create a new keyframe data struct, supplying the type of track that the keyframe data will be applied to.

`type` — The type of keyframe data to create, a constant, listed above.

</details>

**Особенности применения**

- Функция будет возвращать данные о клавиатуре трека struct, которые затем могут быть добавлены к ней до того, как они будут отнесены к клавиатуре struct.

[Карточка темы](../Темы/Asset_Management-Sequences.md#p-19ae3e1f7ca0) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sequences/sequence_keyframedata_new.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sequences/sequence_keyframedata_new.htm)

## sequence_track_new

`sequence_track_new(type)` → `Struct.Track`

**Статус** — Pure=`true`.

С помощью функции можно создать новую последовательность дорожки struct, поставляющую тип трека, который вы хотите создать.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `type` | `Constant.SequenceTrackType` | Обязательный | Тип трека, который должен создаваться, константа, перечисленная выше. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can create a new sequence track struct, supplying the type of track that you wish to make.

`type` — The type of track to create, a constant, listed above.

</details>

**Особенности применения**

- Аргумент типа может быть любым из постоянных параметров актива или параметра под константой последовательности. seqtracktype_message и seqtracktype_moment не могут использоваться, поскольку они относятся к специальным дорожкам.
- Функция возвращает последовательность дорожки struct, которая затем может добавить к ней данные, прежде чем быть присвоена объекту последовательности.

[Карточка темы](../Темы/Asset_Management-Sequences.md#p-57b4af5eae42) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sequences/sequence_track_new.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sequences/sequence_track_new.htm)
