# Asset Management / Sequences

[Все разделы](../Темы.md)

<a id="p-f03fe0e05851"></a>

## Sequence Events, Moments and Broadcast Messages

Помимо всех перечисленных здесь свойств для последовательности struct, у вас также есть возможность добавить специальные свойства "действия" в последовательность. Существует три различных типа свойств "действия", которые могут быть добавлены к объекту последовательности - события, моменты и сообщения - и каждый из них более подробно разъясняется в нижеследующих разделах.

Разделы страницы — Sequence Events, Moments, Broadcast Messages.

Объекты последовательности могут добавлять к ним события, и эти события аналогичны событиям, используемым объектами.

Все события должны быть связаны с функциями, определенными в скрипте, так что для создания события переменная метода должна быть присвоена собственности с правильным названием, указывающим последовательность, какое событие должно называться функцией.

Последовательность struct свойств для различных событий является следующей:

ПРИМЕЧАНИЕ Следует отметить, что в вышеуказанном сценарии самоидентификация может быть опущена и используется только для четкого указания области применения переменной метода, используемой для этого примера.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sequences/Sequence_Events_Moments_Broadcast.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sequences/Sequence_Events_Moments_Broadcast.htm)

<a id="p-d26968097990"></a>

## The Keyframe Data Struct

Когда вы определяете клавиатуру struct для дорожки, вам нужно также определить данные, которые будут связаны с ней. Она состоит из различных каналов, где каждый канал является просто клавиатурой данных.

Разделы страницы — Text Track Data.

Структура ключевых данных содержит следующие переменные:

Воспроизведение переменной Mode может быть одной из следующих постоянных:

struct будет содержать следующие дополнительные переменные, если они будут отнесены к текстовой дорожке (seqtracktype_text):

Структуры последовательности не являются true массивами. В силу этого, вы не можете использовать их с функцией массива.

ПРИМЕЧАНИЕ Константы seqtextkey_left, seqtextkey_center, seqtextkey_right, seqtextkey_justify, seqtextkey_top, seqtextkey_middle, seqtextkey_bottom также работают в качестве альтернатив перечисленным выше константам, однако они депретируются и поддерживаются только в целях наследия.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sequences/Sequence_Structs/The_Keyframe_Data_Struct.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sequences/Sequence_Structs/The_Keyframe_Data_Struct.htm)

<a id="p-12fb2f6ed41e"></a>

## The Keyframe Struct

Каждая дорожка (как она определена на странице, покрывающей строения дорожки) будет иметь одну или несколько выбранных для нее строк ключей (которые вы можете получить из свойств ключей дорожки struct), и каждая из них будет иметь следующие свойства:

Структуры последовательности не являются true массивами. В силу этого, вы не можете использовать их с функцией массива.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sequences/Sequence_Structs/The_Keyframe_Struct.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sequences/Sequence_Structs/The_Keyframe_Struct.htm)

<a id="p-4e190b929519"></a>

## The Sequence Instance Struct

Последовательность, когда она помещается в комнату, устанавливается как элемент слоя, и этот элемент содержит случай последовательности объекта.

Разделы страницы — activeTracks Struct.

Этот случай последовательности объекта будет иметь следующие свойства в своем struct:

В нижеследующей таблице указаны свойства, которые могут быть доступны вам при получении доступа к активной дорожке struct (включенной в массив активных Треков объекта последовательности struct, как поясняется выше).

Структуры последовательности не являются true массивами. В силу этого, вы не можете использовать их с функцией массива.

Несмотря на то, что это имущество уже существует в примере последовательности объекта struct в событии Create, оно заполнено треками только после первого события последовательности Begin Step. Таким образом, первый раз вы найдете значения в этом struct во время первой итерации события последовательности Step.

ПРИМЕЧАНИЕ: Вы можете изменить все эти свойства, за исключением случаев, когда они указаны только для чтения.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sequences/Sequence_Structs/The_Sequence_Instance_Struct.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sequences/Sequence_Structs/The_Sequence_Instance_Struct.htm)

<a id="p-a260fb5b5195"></a>

## The Sequence Object Struct

Последовательность объекта — это название struct, полученное из актива последовательности. Все данные о последовательности хранятся в этом struct в режиме работы и упоминаются любыми элементами последовательности, созданными в комнате.

Разделы страницы — Remarks.

Это struct будет иметь следующие свойства, которые могут быть изменены:

logymode может быть одной из следующих постоянных:

Заметьте, что если вы хотите получить доступ к свойствам последовательности, созданной в The Sequence Editor, вы должны сначала позвонить в функцию sequence_get в индексе активов для извлечения объекта последовательности struct.

Структуры последовательности не являются true массивами. В силу этого, вы не можете использовать их с функцией массива.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sequences/Sequence_Structs/The_Sequence_Object_Struct.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sequences/Sequence_Structs/The_Sequence_Object_Struct.htm)

<a id="p-3afb0d489c9f"></a>

## The Track Struct

Дорожка struct может быть использована либо для дорожок сверху, либо для дорожок под дорожками параметров, и поведение дорожки определяется двумя вещами, его названием и его типом. Структы дорожки создаются с использованием функции sequence_track_new и могут быть извлечены из последовательности активов с помощью активного дорожки объекта The Squence Case Struct или дорожки дорожки Struct.

Разделы страницы — Type, Name, Text Track parameter names (only used under Text tracks), Audio Effect Track parameter names, Interpolation.

На треке struct имеются следующие свойства:

Свойство типа может быть любой из следующих постоянных (эти константы также используются при создании клавиатур и данных клавиатуры):

Название имени может быть любой из следующих строк:

Структуры последовательности не являются true массивами. В силу этого, вы не можете использовать их с функцией массива.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sequences/Sequence_Structs/The_Track_Struct.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sequences/Sequence_Structs/The_Track_Struct.htm)

<a id="p-0952de3509b0"></a>

## Sequences

Последовательность обычно создается в IDE с использованием The Sequence Editor, но они также могут быть созданы и отредактированы с помощью кода.

Разделы страницы — Sequences Basics, Creating a Sequence in Code, Sequence Structs, Events, Moments and Broadcast Messages, Function Reference, Functions, Variables.

Прежде чем посмотреть на доступные функции, важно понять, как последовательности определены в GameMaker и различные термины, которые будут использованы.

Для начала, на верхнем уровне, у вас есть элемент последовательности.

Далее, у вас есть объекты последовательности и точки последовательности объекта, как у вас есть общие объекты и точки объекта.

Если в вашей последовательности есть какие-либо примеры объекта, эти примеры объекта не должны изменять свои image_xscale / image_yscale / image_angle / x / y переменные, поскольку они будут переписаны, когда последовательность обновляет каждый шаг после начала игры. Вы можете проверить in_sequence и только обновить свойства такого объекта, когда эта переменная равна false.

Структуры последовательности не являются true массивами. В силу этого, вы не можете использовать их с функцией массива.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sequences/Sequences.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sequences/Sequences.htm)

<a id="p-7e88679b2042"></a>

## drawn_by_sequence

Это встроенная переменная, являющаяся частью встроенной переменной, созданной для каждого объекта в вашей игре. Она возвращает true, если объект нарисован последовательно, или false, если объект нарисован сам.

Если эта переменная установлена на true, то экземпляр объекта нарисован не там, где он обычно используется в порядке рисования, а нарисован как часть последовательности, которая правильно сортирует объект на другие элементы этой последовательности.

Вы также можете изменить эту переменную, чтобы проверить, сделан ли рисунок последовательностью или сам объект.

Вышеупомянутый код показывает Draw событие, в котором нынешний объект впервые нарисовал себя с помощью draw_self.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sequences/drawn_by_sequence.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sequences/drawn_by_sequence.htm)

<a id="p-853efe800cac"></a>

## in_sequence

Это встроенная переменная, являющаяся частью встроенной переменной, созданной для каждого объекта в вашей игре. Если объект контролируется последовательностью, эта переменная возвратит true, иначе она возвратит false.

Обратите внимание, что эта переменная станет false после окончания последовательности управления, даже если элемент последовательности все еще существует, и станет true, если этот элемент последовательности будет воспроизведен снова.

Вы можете использовать эту переменную в контролируемых игроками (или процессорах) объектах, чтобы убедиться, что они перемещаются по коду только в том случае, если они не в последовательности.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sequences/in_sequence.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sequences/in_sequence.htm)

<a id="p-80bfd7af2240"></a>

## sequence_create

С помощью функции можно создать новый объект последовательности, в который вы можете добавить дорожки. Функция возвращает struct, и вы можете получить доступ к настройке новой последовательности, которую вы создали.

[Сигнатура и параметры sequence_create](../API/Asset_Management-Sequences.md#sequence_create)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sequences/sequence_create.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sequences/sequence_create.htm)

<a id="p-7bd16485b804"></a>

## sequence_destroy

С помощью функции можно уничтожить объект последовательности, который был создан динамическо. Вы поставляете либо объект последовательности struct (как возвращено функцией sequence_create()), либо идентификатор последовательности (как возвращено функцией layer_sequence_get_sequence()), либо из последовательности объекта struct.

[Сигнатура и параметры sequence_destroy](../API/Asset_Management-Sequences.md#sequence_destroy)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sequences/sequence_destroy.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sequences/sequence_destroy.htm)

<a id="p-0cf0cde8acde"></a>

## sequence_exists

С помощью функции можно проверить, существует ли объект последовательности или нет. Вы поставляете либо объект последовательности struct (как возвращено функцией sequence_create() или sequence_get()), либо идентификатор последовательности (как возвращено функцией layer_sequence_get_sequence() или из примера последовательности объекта struct, или индекс браузера актива), и функция возвращает true, если объект последовательности существует, или false, если он не существует.

[Сигнатура и параметры sequence_exists](../API/Asset_Management-Sequences.md#sequence_exists)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sequences/sequence_exists.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sequences/sequence_exists.htm)

<a id="p-5994e9e106af"></a>

## sequence_get

С помощью функции можно извлечь объект последовательности из актива последовательности. Вы поставляете актив для последовательности, как она определена в 'Asset Browser', и функция возвращает объект последовательности struct, который затем может быть доступен, или -1, если последовательность не существует или если указанный индекс активов не является последовательностью.

[Сигнатура и параметры sequence_get](../API/Asset_Management-Sequences.md#sequence_get)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sequences/sequence_get.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sequences/sequence_get.htm)

<a id="p-432e74067d07"></a>

## sequence_get_objects

С помощью функции можно получить массив из всех индексов объектов, которые имеют случайные примеры объекта, созданные в данной последовательности. Вы поставляете либо объект последовательности struct (как возвращено функцией sequence_create() или sequence_get()), либо идентификатор последовательности (как возвращено функцией layer_sequence_get_sequence() или из последовательности объекта struct) и функция возвращает массив, где каждый элемент в массиве равен object_index для различных объектов, используемых последовательностью для создания значений объекта.

[Сигнатура и параметры sequence_get_objects](../API/Asset_Management-Sequences.md#sequence_get_objects)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sequences/sequence_get_objects.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sequences/sequence_get_objects.htm)

<a id="p-27f6d3c0cafa"></a>

## sequence_instance

Это встроенная переменная, являющаяся частью встроенной переменной, созданной для каждого объекта в вашей игре. Если объект контролируется последовательностью, эта переменная будет содержать случай последовательности объекта struct для случая последовательности, контролирующего объект, иначе будет undefined.

Обратите внимание, что эта переменная станет undefined после окончания контрольной последовательности, даже если элемент последовательности все еще существует, и получит struct снова, если этот элемент последовательности будет воспроизведен повторно.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sequences/sequence_instance.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sequences/sequence_instance.htm)

<a id="p-66092a8d9a25"></a>

## sequence_instance_override_object

С помощью функции можно изменить (заменить) все случайные примеры объекта, используемого в последовательности с другим объектом или только первый экземпляр объекта с данным объектом.

[Сигнатура и параметры sequence_instance_override_object](../API/Asset_Management-Sequences.md#sequence_instance_override_object)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sequences/sequence_instance_override_object.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sequences/sequence_instance_override_object.htm)

<a id="p-fc21866cecae"></a>

## sequence_keyframe_new

С помощью функции можно создать новую клавиатуру дорожки struct, поставляющую тип трека, к которому будет применяться клавиатура.

[Сигнатура и параметры sequence_keyframe_new](../API/Asset_Management-Sequences.md#sequence_keyframe_new)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sequences/sequence_keyframe_new.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sequences/sequence_keyframe_new.htm)

<a id="p-19ae3e1f7ca0"></a>

## sequence_keyframedata_new

С помощью функции можно создать новые клавиатурные данные struct, показывая тип трека, к которому будут применяться данные клавиатуры.

[Сигнатура и параметры sequence_keyframedata_new](../API/Asset_Management-Sequences.md#sequence_keyframedata_new)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sequences/sequence_keyframedata_new.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sequences/sequence_keyframedata_new.htm)

<a id="p-57b4af5eae42"></a>

## sequence_track_new

С помощью функции можно создать новую последовательность дорожки struct, поставляя тип актива или параметр дорожки, который вы хотите создать.

[Сигнатура и параметры sequence_track_new](../API/Asset_Management-Sequences.md#sequence_track_new)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sequences/sequence_track_new.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sequences/sequence_track_new.htm)
