# Asset Management / Timelines

[Все разделы](../Темы.md)

<a id="p-babbadeea560"></a>

## Timelines

Временные линии используются для контроля за событиями в вашей игре, и основаны на "моментах", где "момент" является просто одним игровым шагом. Эти временные параметры обычно создаются из Asset Browser с использованием редактора временной линии таким же образом, как и объект, т.е. вы создаете хронологию, затем в каждый момент, который вы требуете сделать действие вы добавляете какой-то код или GML Visual значок для его выполнения.

Ниже приводятся функции для добавления и манипулирования временными линиями внутри вашей игры:

Следующие переменные являются "встроенными" для всех объектов, чтобы облегчить работу с временными линиями и дать вам контроль над ними:

Заметьте, что вы можете найти дополнительную информацию о встроенных переменных объектов здесь: встроенных переменных в объекте.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Timelines/Timelines.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Timelines/Timelines.htm)

<a id="p-d5b5cfde6a2a"></a>

## timeline_add

С помощью функции можно добавить новый (пустый) хронометр в вашу игру. Функция возвращает индекс этой новой временной линии, который должен храниться в переменной для всех дополнительных функций, связанных с этой новой временной линией. Вы также должны обязательно использовать функцию timeline_delete(), когда вы больше не хотите использовать временную линию (как в конце комнаты), чтобы предотвратить любую возможную утечку памяти, которая может замедлить или повредить вашу игру.

[Сигнатура и параметры timeline_add](../API/Asset_Management-Timelines.md#timeline_add)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Timelines/timeline_add.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Timelines/timeline_add.htm)

<a id="p-c829faff55c2"></a>

## timeline_clear

С этой функцией можно очистить конкретную временную линию "моментов", удалить все коды и действия для этой временной линии и оставить пустой.

[Сигнатура и параметры timeline_clear](../API/Asset_Management-Timelines.md#timeline_clear)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Timelines/timeline_clear.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Timelines/timeline_clear.htm)

<a id="p-7925806c78c5"></a>

## timeline_delete

С помощью функции можно удалить любую временную линию из вашей игры. Если эта временная линия была создана в GameMaker Asset Browser, пожалуйста, обратите внимание, что она полностью удалена из игры и попытайтесь вызвать индексированную временную линию снова после использования этой функции вызовет ошибку. Если временная линия была создана динамическо с использованием функции timeline_add(), то эта функция должна быть использована в момент, когда временная линия больше не нужна для предотвращения утечки памяти, которая может замедлить (и в конечном итоге повредить) вашу игру.

[Сигнатура и параметры timeline_delete](../API/Asset_Management-Timelines.md#timeline_delete)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Timelines/timeline_delete.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Timelines/timeline_delete.htm)

<a id="p-52a30346126d"></a>

## timeline_exists

С помощью функции можно проверить и посмотреть, существует ли временная линия (возвращение true) или нет (возвращение false). Это особенно полезно при создании временных линий динамическо с использованием функции timeline_add(), но вы должны отметить, что если вы ищете непервоначальную переменную (которая в противном случае была бы присвоена индексу временной линии), то будет допущена ошибка.

[Сигнатура и параметры timeline_exists](../API/Asset_Management-Timelines.md#timeline_exists)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Timelines/timeline_exists.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Timelines/timeline_exists.htm)

<a id="p-5ea6e2948409"></a>

## timeline_get_name

Функция служит для получения имени временной линии как строки. Если временная линия была создана динамическо с использованием функции timeline_add(), то имя возвращено будет иметь формат "__newtimelineN", где "N" - число временной линии (начиная с 0). Обратите внимание, что это только строка и не может быть использована для прямой ссылки на временную линию, для чего вам понадобится индекс времени.

[Сигнатура и параметры timeline_get_name](../API/Asset_Management-Timelines.md#timeline_get_name)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Timelines/timeline_get_name.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Timelines/timeline_get_name.htm)

<a id="p-301b28c0e964"></a>

## timeline_index

Эта переменная содержит индекс времени, который в настоящее время ассоциируется с объектом.

Вы можете установить это в конкретную временную линию, чтобы использовать эту, или установить ее на -1, чтобы прекратить использование временной линии для случая объекта (если для примера объекта не определена хронология, то неверный идентификатор (сохранение - 1) также возвращается).

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Timelines/timeline_index.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Timelines/timeline_index.htm)

<a id="p-d23359bfc512"></a>

## timeline_loop

Эта переменная будет возвращаться независимо от того, вращается временная линия (true) или нет (false). Вы можете изменить эту переменную, чтобы включить или выключить петлю, и она работает с отрицательной скоростью временной линии (если положение временной линии будет ниже 0, то она начнет снова в последний определенный момент).

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Timelines/timeline_loop.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Timelines/timeline_loop.htm)

<a id="p-79e7bad76db8"></a>

## timeline_max_moment

Эта функция возвращает значение момента, в котором хронология исполняет свое окончательное действие. Если у вас есть хронология с 8 различными действиями, разделёнными на 20 минут, эта функция возвращает моментическое значение последнего действия в этой хронологии, которое будет 160.

[Сигнатура и параметры timeline_max_moment](../API/Asset_Management-Timelines.md#timeline_max_moment)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Timelines/timeline_max_moment.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Timelines/timeline_max_moment.htm)

<a id="p-faec852ecb4e"></a>

## timeline_moment_add_script

С помощью функции можно динамическо добавить функцию сценария в временные линии на любой заданной "момент" в пределах этой временной линии, где "момент" является эквивалентом одной игры тика (или шага).

[Сигнатура и параметры timeline_moment_add_script](../API/Asset_Management-Timelines.md#timeline_moment_add_script)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Timelines/timeline_moment_add_script.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Timelines/timeline_moment_add_script.htm)

<a id="p-4995737d76e4"></a>

## timeline_moment_clear

С помощью функции можно очистить конкретный момент любой ранее определенной временной линии всех кодов и действий.

[Сигнатура и параметры timeline_moment_clear](../API/Asset_Management-Timelines.md#timeline_moment_clear)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Timelines/timeline_moment_clear.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Timelines/timeline_moment_clear.htm)

<a id="p-f9228b5ca66f"></a>

## timeline_position

Эта переменная поддерживает текущее положение (момент) временная линия в настоящее время на. Вы можете изменить это значение, чтобы пропустить части временной линии, повторить части или запустить временную линию снова с самого начала.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Timelines/timeline_position.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Timelines/timeline_position.htm)

<a id="p-1a1e85fd95c9"></a>

## timeline_running

Эта переменная поддерживает текущее состояние установленной временной линии и возвращает true, если она работает, и false, если нет. Вы также можете установить эту переменную либо в true, либо false для запуска и остановки временной линии в любое время. Следует отметить, что остановленная временная линия не перезагрузится, и поэтому начинайте ее снова в более позднее время, начиная с того момента, когда она была остановлена.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Timelines/timeline_running.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Timelines/timeline_running.htm)

<a id="p-163e4b5f0116"></a>

## timeline_size

С помощью функции можно получить общее число активных моментов для временной линии ( &amp;quot; активный &amp;quot; момент - это момент, который имеет код или GML Visual добавлен). Это может быть полезно при создании динамических временных интервалов с использованием timeline_moment_add_script и timeline_moment_clear функций, как вы можете проверить правильное количество активных моментов или нет вообще.

[Сигнатура и параметры timeline_size](../API/Asset_Management-Timelines.md#timeline_size)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Timelines/timeline_size.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Timelines/timeline_size.htm)

<a id="p-184cae484755"></a>

## timeline_speed

Эта встроенная переменная соответствует скорости времени, которое в настоящее время назначено объекту.

Обычно на каждом шагу положение в временной линии увеличивается на 1, однако вы можете изменить эту сумму, установив эту переменную на другое значение.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Timelines/timeline_speed.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Timelines/timeline_speed.htm)
