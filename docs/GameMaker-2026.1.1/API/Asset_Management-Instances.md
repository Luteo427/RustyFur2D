# Asset Management / Instances

[Алфавитный указатель](../Функции.md)

## alarm_get

`alarm_get(index)` → `Real`

**Статус** — Pure=`true`.

Читает оставшееся число шагов у одного из двенадцати таймеров Alarm текущего экземпляра. Параметр index выбирает таймер с номером от 0 до 11.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Real` | Обязательный | Номер таймера Alarm от 0 до 11. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to get the current value of the given alarm. This is an alternative method to getting the alarm array value directly.

`index` — The alarm index to get, from 0 to 11.

</details>

[Карточка темы](../Темы/Asset_Management-Instances.md#p-31b57c85cdb2) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Instances/alarm_get.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Instances/alarm_get.htm)

## alarm_set

`alarm_set(index, value)` → `Undefined`

**Статус** — Pure=`false`.

Устанавливает счётчик выбранного таймера Alarm текущего экземпляра. Время измеряется шагами игры. Номер таймера лежит в диапазоне от 0 до 11.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Real` | Обязательный | Номер таймера Alarm от 0 до 11. |
| `value` | `Real` | Обязательный | Значение (всего) для включения напоминания. |

Подсказка имён компилятора — `alarm_set(index,count)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to set an alarm. This is an alternative method to setting the alarm array directly.

`index` — The alarm index to set, from 0 to 11.

`value` — The value (an integer) to set the alarm to.

</details>

[Карточка темы](../Темы/Asset_Management-Instances.md#p-65cf45e2e430) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Instances/alarm_set.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Instances/alarm_set.htm)

## instance_activate_all

`instance_activate_all([collision_space])` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно указать GameMaker, чтобы активировать все случаи, которые ранее были отключены в помещении. Обратите внимание, что активация не является мгновенной, и объект, который был активирован таким образом, не будет считаться активным до конца события, когда была названа функция.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `collision_space` | `colspace` | Необязательный | Место столкновения, в котором рассматриваются случайные экземпляры объекта, по умолчанию находится в пространстве столкновения, в котором называется объект. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can tell GameMaker to activate all instances that have been previously deactivated in a room. Note that activation is not instantaneous, and an instance that has been activated in this way will not be considered to be active until the end of the event in which the function was called.

`collision_space` — The collision space in which to consider instances, defaults to the collision space the calling instance is in.

</details>

[Карточка темы](../Темы/Asset_Management-Instances.md#p-b1b455600a1f) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Instances/Deactivating_Instances/instance_activate_all.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Instances/Deactivating_Instances/instance_activate_all.htm)

## instance_activate_layer

`instance_activate_layer(layer_id)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно активировать слой, который был отключен ранее. Обратите внимание, что активация не является мгновенной, и экземпляр объекта, который был активирован таким образом, не будет считаться активным до конца события, в котором была названа функция.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `layer_id` | `String,Id.Layer` | Обязательный | Используемая строка (или значение) ID слоя |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can activate a layer that has been deactivated previously. Note that activation is not instantaneous, and an instance that has been activated in this way will not be considered to be active until the end of the event in which the function was called.

`layer_id` — The layer ID string (or value) to be used

</details>

[Карточка темы](../Темы/Asset_Management-Instances.md#p-4ff344fa473f) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Instances/Deactivating_Instances/instance_activate_layer.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Instances/Deactivating_Instances/instance_activate_layer.htm)

## instance_activate_object

`instance_activate_object(obj, [collision_space])` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно активировать один экземпляр объекта или все экземпляры объекта из всех тех, которые были отключены ранее. Обратите внимание, что если вы отключили экземпляр объекта или объект, который был обозначен как &amp;lt; &amp;lt; стойкий &amp;gt; &amp;gt; , то вам нужно будет вновь активировать его с этой функцией до смены комнаты, в противном случае он не будет перенесен и будет вычеркнут вместо него. Заметьте также, что активация не является мгновенной, и объект, который был активирован таким образом, не будет считаться активным до конца события, в котором была названа функция.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `obj` | `Asset.GMObject,Id.Instance,Constant.All` | Обязательный | Пример объекта или объекта для активации (могут также использоваться все ключевые слова). |
| `collision_space` | `colspace` | Необязательный | Место столкновения, в котором рассматриваются случайные экземпляры объекта, по умолчанию находится в пространстве столкновения, в котором называется объект. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can activate a single instance or all instances of a specific object from all those that have been deactivated previously. Note that if you have deactivated an instance or object that has been flagged as Persistent, then you will need to reactivate it again with this function before changing room, otherwise it will not be carried over and will be discarded instead. Note too that activation is not instantaneous, and an instance that has been activated in this way will not be considered to be active until the end of the event in which the function was called.

`obj` — The object or instance to activate (the keyword all can also be used).

`collision_space` — The collision space in which to consider instances, defaults to the collision space the calling instance is in.

</details>

[Карточка темы](../Темы/Asset_Management-Instances.md#p-dafd64876a44) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Instances/Deactivating_Instances/instance_activate_object.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Instances/Deactivating_Instances/instance_activate_object.htm)

## instance_activate_region

`instance_activate_region(left, top, width, height, inside, [collision_space])` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно определить область в комнате для активации объектов, которые ранее были отключены. Район может быть обозначен как «внутренний» или «внешний».

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `left` | `Real` | Обязательный | Для активации координат х левой части прямоугольного района. |
| `top` | `Real` | Обязательный | Координаты y верхней части прямоугольной области для активации. |
| `width` | `Real` | Обязательный | Ширина области, чтобы активировать. |
| `height` | `Real` | Обязательный | Высота региона, чтобы активировать. |
| `inside` | `Bool` | Обязательный | Активировать ли образцы объекта внутри региона (true) или снаружи (false). |
| `collision_space` | `colspace` | Необязательный | Место столкновения, в котором рассматриваются случайные экземпляры объекта, по умолчанию находится в пространстве столкновения, в котором называется объект. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can define a region within the room to activate instances that have previously been deactivated. The region can either be flagged as "inside" or "outside".

`left` — The x coordinate of the left of the rectangular region to activate.

`top` — The y coordinate of the top of the rectangular region to activate.

`width` — The width of the region to activate.

`height` — The height of the region to activate.

`inside` — Whether to activate instances on the inside of the region (true) or the outside (false).

`collision_space` — The collision space in which to consider instances, defaults to the collision space the calling instance is in.

</details>

**Особенности применения**

- Пример объекта активирует регион. Вы можете увидеть на изображении выше, что экземпляр объекта "яблока" всегда активирован, потому что, даже если сам спринтный образ не пересекает область, вот и вся коробка.

[Карточка темы](../Темы/Asset_Management-Instances.md#p-7f18bb1dff55) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Instances/Deactivating_Instances/instance_activate_region.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Instances/Deactivating_Instances/instance_activate_region.htm)

## instance_change

`instance_change(obj, perf)` → `Undefined`

**Статус** — устаревшее объявление, Pure=`false`.

Вы можете использовать эту функцию, чтобы изменить один экземпляр объекта на другой экземпляр объекта другого объекта, и при этом решить, выполнять ли первоначальное событие объекта в деле Разрушение и Clean Up события и новое объектное событие Create.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `obj` | `Asset.GMObject` | Обязательный | Новый объект, который вызывает объект, изменится. |
| `perf` | `Bool` | Обязательный | Будет ли новый объект создавать и уничтожать события (true) или нет (false). |

Подсказка имён компилятора — `instance_change(obj,performevents)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

You can use this function to change one instance of an object into another instance of a different object, and while doing so decide whether to perform the initial instance's Destroy and Clean Up Events and the new instance's Create Event.

`obj` — The new object the calling object will change into.

`perf` — Whether to perform that new object's create and destroy events (true) or not (false).

</details>

**Особенности применения**

- ВО ВРЕМЯ Сменить физику с помощью случая объекта, его физические свойства не будут перенесены в новый экземпляр объекта. Поэтому у вас должен быть код, чтобы "перенести" физическое состояние текущего объекта на новый экземпляр объекта или определить физические свойства нового объекта в своем Create случае или в редакторе объекта.
- Таким образом, вы можете (например) изменить бомбу в взрыв - в этом случае аргумент "perf" вероятно будет true, так как вы хотите, чтобы бомба исполнила свое Уничтожение и Clean Up Событие, а также взрыв для выполнения Create События - или вы можете изменить ваш персонаж игрока на другой - в этом случае аргумент "perf" вероятно будет false, так как вы не хотите, чтобы объект совершал свои Create и Clean Up события, так что он сохраняет те же свойства.
- Следует отметить, что изменение объекта означает, что вы не должны предпринимать дальнейших действий с этим объектным примером до следующего шага, в частности пытаясь получить доступ к переменным и т.д., поскольку это вызовет ошибку.

[Карточка темы](../Темы/Asset_Management-Instances.md#p-57c639fd8408) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Instances/instance_change.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Instances/instance_change.htm)

## instance_copy

`instance_copy(perf)` → `Id.Instance`

**Статус** — Pure=`false`.

С помощью функции можно "скопировать" объектный пример, так как это создаст новую версию объекта, запускающего код в том же положении.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `perf` | `Bool` | Обязательный | Провести ли новый объект Create события (true) или нет (false). |

Подсказка имён компилятора — `instance_copy(performevent)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can "clone" an instance as this will create a new version of the instance running the code at its same position.

`perf` — Whether to perform the new instance's Create event (true) or not (false).

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ, если вы решили не выполнять Create события, вы можете столкнуться с ошибками, если объект зависит от любых переменных, инициализированных в этом случае.
- Аргумент перфа используется для указания этого нового объекта выполнить Create событие или нет.

[Карточка темы](../Темы/Asset_Management-Instances.md#p-e372aae8d6d1) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Instances/instance_copy.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Instances/instance_copy.htm)

## instance_create_depth

`instance_create_depth(x, y, depth, obj, [var_struct])` → `Id.Instance`

**Статус** — Pure=`false`.

Создаёт экземпляр на заданной глубине комнаты. Возвращает ID созданного экземпляра. Через необязательную структуру можно передать начальные значения, доступные уже в Create.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `x` | `Real` | Обязательный | Положение x объект будет создан в |
| `y` | `Real` | Обязательный | Положение y объекта будет создано в |
| `depth` | `Real` | Обязательный | Глубина для назначения созданного объекта |
| `obj` | `Asset.GMObject` | Обязательный | Индекс объекта для создания объекта |
| `var_struct` | `Struct` | Необязательный | Структура, содержащая переменные, которые копируются в новом объекте до события Create |

Подсказка имён компилятора — `instance_create_depth(x,y,depth,obj,var_struct*,...)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can create a new instance of the specified object at any given point within the room and at the depth specified.

`x` — The x position the object will be created at

`y` — The y position the object will be created at

`depth` — The depth to assign the created instance to

`obj` — The object index of the object to create an instance of

`var_struct` — A structure that contains variables that are copied into the new instance before the Create Event is called

</details>

**Особенности применения**

- В этом слое не будет выводиться ни одного слоя, хотя все события будут по-прежнему нормально работать.
- ПРИМЕЧАНИЕ Эта функция ведет себя по-другому, когда вы называете ее после вызова функции изменения комнаты в том же случае. Подробности см. в примечании к пункту room_goto.
- Последний аргумент, var_struct, является факультативным и принимает struct, содержащий дополнительные переменные для нового объекта, или пустой struct или undefined, чтобы не переходить на какие-либо переменные. Изменения из этого struct применяются к новому объектному случаю до начала его Create событий, но после его переменных определений.
- Обратите внимание, что эта функция фактически создаст слой комнаты для примера объекта, поскольку все объекты должны находиться на слое в комнате, но поскольку это управляемый слой (т.е. не тот, который вы создали с помощью кода или в комнате, а тот, который GameMaker создал автоматически).
- Эта функция возвращает идентификатор нового объекта, который затем может храниться в переменной и использоваться для доступа к этому объекту.

[Карточка темы](../Темы/Asset_Management-Instances.md#p-16cffcd02a70) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Instances/instance_create_depth.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Instances/instance_create_depth.htm)

## instance_create_layer

`instance_create_layer(x, y, layer_id, obj, [var_struct])` → `Id.Instance`

**Статус** — Pure=`false`.

Создаёт экземпляр объекта в точке (x, y) на указанном слое экземпляров и возвращает его ID. Поля var_struct применяются после Variable Definitions и до Create. Сам Create завершается до возврата из функции.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `x` | `Real` | Обязательный | Горизонтальная координата в комнате. |
| `y` | `Real` | Обязательный | Вертикальная координата в комнате. |
| `layer_id` | `String,Id.Layer` | Обязательный | Имя слоя экземпляров или его идентификатор. |
| `obj` | `Asset.GMObject` | Обязательный | Ресурс объекта, экземпляр которого требуется создать. |
| `var_struct` | `Struct` | Необязательный | Начальные значения полей экземпляра. Доступны в его событии Create. |

Подсказка имён компилятора — `instance_create_layer(x,y,layer_id_or_name,obj,var_struct*,...)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can create a new instance of the specified object at any given point within the room and on the layer specified. The layer can be identified using the layer ID value (as returned by the function layer_create()) or by the name of the layer (as a string, for example "instance_layer") as defined in the Room Editor.

`x` — The x position the object will be created at

`y` — The y position the object will be created at

`layer_id` — The layer ID (or name) to assign the created instance to

`obj` — The object index of the object to create an instance of

`var_struct` — A structure that contains variables that are copied into the new instance before the Create Event is called

</details>

**Особенности применения**

- В этом слое не будет выводиться ни одного слоя, хотя все события будут по-прежнему нормально работать.
- ПРИМЕЧАНИЕ Эта функция ведет себя по-другому, когда вы называете ее после вызова функции изменения комнаты в том же случае. Подробности см. в примечании к пункту room_goto.
- Последний аргумент, var_struct, является факультативным и принимает struct, содержащий дополнительные переменные для нового объекта, или пустой struct или undefined, чтобы не переходить на какие-либо переменные. Изменения из этого struct применяются к новому объектному случаю до начала его Create событий, но после его переменных определений.
- Эта функция возвращает идентификатор нового объекта, который затем может храниться в переменной и использоваться для доступа к этому объекту.

[Карточка темы](../Темы/Asset_Management-Instances.md#p-bbf059ad347f) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Instances/instance_create_layer.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Instances/instance_create_layer.htm)

## instance_deactivate_all

`instance_deactivate_all(notme, [collision_space])` → `Undefined`

**Статус** — Pure=`false`.

Эта функция отключит все случаи, которые находятся в комнате в момент запуска кода. Обратите внимание, что деактивация не является мгновенной, и объект, который был отключен таким образом, не будет считаться неактивным до конца события, когда была названа функция.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `notme` | `Bool` | Обязательный | Оставить ли сигнал вызова включенным (верным) или нет (ложным). |
| `collision_space` | `colspace` | Необязательный | Место столкновения, в котором рассматриваются случайные экземпляры объекта, по умолчанию находится в пространстве столкновения, в котором называется объект. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will deactivate all instances that are in the room at the moment that the code is run. Note that deactivation is not instantaneous, and an instance that has been deactivated in this way will not be considered to be inactive until the end of the event in which the function was called.

`notme` — Whether to keep the calling instance activated (true) or not (false).

`collision_space` — The collision space in which to consider instances, defaults to the collision space the calling instance is in.

</details>

**Особенности применения**

- Если вы отключаете объектный пример в начале комнаты (т.е. из кода создания комнаты, или из объекта Create события объекта в комнате), все объектные примеры, помещаемые в комнате с Room Editor, будут по-прежнему проходить Create, прежде чем быть отключены.
- Деактивация объектов, в которых была включена физика, не остановит их фиксаторы от взаимодействия в рамках физики. Для этого вы должны установить их phy_active переменную на true или false, когда вы активируете/деактивируете объект.

[Карточка темы](../Темы/Asset_Management-Instances.md#p-4ded484d18db) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Instances/Deactivating_Instances/instance_deactivate_all.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Instances/Deactivating_Instances/instance_deactivate_all.htm)

## instance_deactivate_layer

`instance_deactivate_layer(layer)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно деактивировать все экземпляры объекта, отнесенные к конкретному слою. Обратите внимание, что деактивация не является мгновенной, и экземпляр объекта, который был отключен таким образом, не будет считаться неактивным до конца события, в котором была названа функция.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `layer` | `Id.Layer,String` | Обязательный | Используемая строка (или значение) ID слоя |

Подсказка имён компилятора — `instance_deactivate_layer(layer_id)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can deactivate all instances assigned to a specific layer. Note that deactivation is not instantaneous, and an instance that has been deactivated in this way will not be considered to be inactive until the end of the event in which the function was called.

`layer` — The layer ID string (or value) to be used

</details>

**Особенности применения**

- Если вы отключаете объектный пример в начале комнаты (т.е. из кода создания комнаты, или из объекта Create события объекта в комнате), все объектные примеры, помещаемые в комнате с Room Editor, будут по-прежнему проходить Create, прежде чем быть отключены.
- Деактивация объектов, в которых была включена физика, не остановит их фиксаторы от взаимодействия в рамках физики. Для этого вы должны установить их phy_active переменную на true или false, когда вы активируете/деактивируете объект.

[Карточка темы](../Темы/Asset_Management-Instances.md#p-4b5e1e82bab6) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Instances/Deactivating_Instances/instance_deactivate_layer.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Instances/Deactivating_Instances/instance_deactivate_layer.htm)

## instance_deactivate_object

`instance_deactivate_object(obj, [collision_space])` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно деактивировать один экземпляр объекта или все экземпляры объекта конкретного объекта из всех ранее активированных объектов. Обратите внимание, что деактивация не является мгновенной, и экземпляр объекта, который был отключен таким образом, не будет считаться неактивным до конца события, в котором была включена функция.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `obj` | `Asset.GMObject,Id.Instance,Constant.All` | Обязательный | Пример объекта или объекта для отключения (может также использоваться ключевое слово). |
| `collision_space` | `colspace` | Необязательный | Место столкновения, в котором рассматриваются случайные экземпляры объекта, по умолчанию находится в пространстве столкновения, в котором называется объект. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can deactivate a single instance or all instances of a specific object from all those that have been activated previously. Note that deactivation is not instantaneous, and an instance that has been deactivated in this way will not be considered to be inactive until the end of the event in which the function was called.

`obj` — The object or instance to deactivate (the keyword all can also be used).

`collision_space` — The collision space in which to consider instances, defaults to the collision space the calling instance is in.

</details>

**Особенности применения**

- Если вы отключаете объектный пример в начале комнаты (т.е. из кода создания комнаты, или из объекта Create события объекта в комнате), все объектные примеры, помещаемые в комнате с Room Editor, будут по-прежнему проходить Create, прежде чем быть отключены.
- Деактивация объектов, в которых была включена физика, не остановит их фиксаторы от взаимодействия в рамках физики. Для этого вы должны установить их phy_active переменную на true или false, когда вы активируете/деактивируете объект.

[Карточка темы](../Темы/Asset_Management-Instances.md#p-01bb2ba73073) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Instances/Deactivating_Instances/instance_deactivate_object.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Instances/Deactivating_Instances/instance_deactivate_object.htm)

## instance_deactivate_region

`instance_deactivate_region(left, top, width, height, inside, notme, [collision_space])` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно определить область в помещении для деактивации ранее активированных объектов. Район может быть обозначен как "внутренний" или "внешний".

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `left` | `Real` | Обязательный | x координаты слева от прямоугольной области для деактивации. |
| `top` | `Real` | Обязательный | Координаты y верхней части прямоугольной области для отключения. |
| `width` | `Real` | Обязательный | Ширина района, чтобы деактивировать. |
| `height` | `Real` | Обязательный | Высота региона, чтобы деактивировать. |
| `inside` | `Bool` | Обязательный | Следует ли деактивировать образцы объекта внутри региона (true) или снаружи (false). |
| `notme` | `Bool` | Обязательный | Изъять ли звонок из деактивации (правда) или нет (ложно). |
| `collision_space` | `colspace` | Необязательный | Место столкновения, в котором рассматриваются случайные экземпляры объекта, по умолчанию находится в пространстве столкновения, в котором называется объект. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can define a region within the room to deactivate instances that have previously been activated. The region can either be flagged as "inside" or "outside".

`left` — The x coordinate of the left of the rectangular region to deactivate.

`top` — The y coordinate of the top of the rectangular region to deactivate.

`width` — The width of the region to deactivate.

`height` — The height of the region to deactivate.

`inside` — Whether to deactivate instances on the inside of the region (true) or the outside (false).

`notme` — Whether to exclude the calling instance from deactivation (true) or not (false).

`collision_space` — The collision space in which to consider instances, defaults to the collision space the calling instance is in.

</details>

**Особенности применения**

- Если вы отключаете объектный пример в начале комнаты (т.е. из кода создания комнаты, или из объекта Create события объекта в комнате), все объектные примеры, помещаемые в комнате с Room Editor, будут по-прежнему проходить Create, прежде чем быть отключены.
- Деактивация объектов, в которых была включена физика, не остановит их фиксаторы от взаимодействия в рамках физики. Для этого вы должны установить их phy_active переменную на true или false, когда вы активируете/деактивируете объект.
- Пример с деактивацией области вы можете увидеть на изображении выше, что экземпляр объекта "яблока" всегда бездействует, потому что, даже если сам спринт не пересекается с этим районом, связующий ящик работает.

[Карточка темы](../Темы/Asset_Management-Instances.md#p-02bf4d30c2af) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Instances/Deactivating_Instances/instance_deactivate_region.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Instances/Deactivating_Instances/instance_deactivate_region.htm)

## instance_destroy

`instance_destroy([id], [execute_event_flag])` → `Undefined`

**Статус** — Pure=`false`.

Запускает уничтожение экземпляра. После вызова оставшиеся инструкции текущего события ещё могут выполниться. Учитывайте это, если следующие строки обращаются к данным, освобождённым в Destroy или Clean Up.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `id` | `Asset.GMObject,Id.Instance,Constant.All` | Необязательный | Пример объекта ID или object_index для уничтожения (факультативно, по умолчанию является случай вызова объекта) |
| `execute_event_flag` | `Bool` | Необязательный | Установить на true или false для выполнения события уничтожения или нет (факультативно, по умолчанию true) |

Подсказка имён компилятора — `instance_destroy(id*,execute_event_flag*,...)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

You call this function whenever you wish to destroy an instance, normally triggering a Destroy Event and also a Clean Up Event.

`id` — The instance ID or object_index to destroy (optional, default is the calling instance)

`execute_event_flag` — Set to true or false to perform the destroy event or not (optional, default is true)

</details>

**Особенности применения**

- Это пропустит Событие Уничтожения, но Clean Up событие все еще будет называться.
- Эта функция не уничтожает выключённый объект. Вы должны убедиться, что все объекты, которые вы хотите уничтожить, активированы с помощью функции активации объекта.
- Второй факультативный флаг позволяет вам "отключить" Событие Разрушения для объекта, который уничтожается.
- Стоит отметить, что, когда вы уничтожаете объектный случай, это событие вызывается сразу же после кода или действия, которое называет функцию уничтожения.

[Карточка темы](../Темы/Asset_Management-Instances.md#p-40e5627e3282) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Instances/instance_destroy.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Instances/instance_destroy.htm)

## instance_exists

`instance_exists(obj)` → `Bool`

**Статус** — Pure=`true`.

Проверяет наличие активного экземпляра. При передаче ресурса объекта проверяет, есть ли подходящий экземпляр этого объекта. При передаче ID проверяет конкретный экземпляр.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `obj` | `Id.Instance,Asset.GMObject,Undefined` | Обязательный | Пример объекта или объекта для проверки наличия. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function checks if any instance of the given Object handle exists in the room, or whether the given specific Instance handle exists in the room.

`obj` — The object or instance to check for the existence of.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Эта функция не учитывает те случаи отключения объекта с использованием функции отключения объекта.

[Карточка темы](../Темы/Asset_Management-Instances.md#p-c42d3a002018) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Instances/instance_exists.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Instances/instance_exists.htm)

## instance_find

`instance_find(obj, n)` → `Id.Instance`

**Статус** — Pure=`true`.

Все примеры объектов имеют уникальный идентификатор (id), который может быть использован для их модификации и манипулирования во время игры, но вы не всегда можете знать, что является идентификатором для конкретного объекта, и поэтому эта функция может помочь, как вы можете использовать его для итерации через них, чтобы найти то, что вам нужно.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `obj` | `Asset.GMObject,Constant.All` | Обязательный | Объект для поиска N-го объекта |
| `n` | `Real` | Обязательный | Номер объектного примера. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

All instances have a unique identifier (id) which can be used to modify and manipulate them while a game is running, but you may not always know what the id for a specific instance is and so this function can help as you can use it to iterate through all of them to find what you need.

`obj` — The object to find the nth instance of

`n` — The number of the instance to find.

</details>

**Особенности применения**

- Максимальное значение для "n" в этой функции будет составлять

[Карточка темы](../Темы/Asset_Management-Instances.md#p-e93468c7bca8) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Instances/instance_find.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Instances/instance_find.htm)

## instance_furthest

`instance_furthest(x, y, obj)` → `Id.Instance`

**Статус** — Pure=`true`.

Эта функция проверяет все экземпляры объекта данного объекта, чтобы увидеть, какой из них наиболее удален от данной точки x/y.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `x` | `Real` | Обязательный | Место для проверки. |
| `y` | `Real` | Обязательный | Положение у, которое нужно проверить. |
| `obj` | `Asset.GMObject,Constant.All` | Обязательный | Объект для проверки на экземпляр объекта. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will check all the instances of the given object to see which is furthest from the given x/y point.

`x` — The x position to check.

`y` — The y position to check.

`obj` — The object to check for instances of.

</details>

[Карточка темы](../Темы/Asset_Management-Instances.md#p-ccfdea69166b) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Instances/instance_furthest.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Instances/instance_furthest.htm)

## instance_id_get

`instance_id_get(index)` → `Real`

**Статус** — Pure=`true`.

С помощью функции можно получить уникальное идентификационное значение любого объекта из текущего списка активных объектов.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Id.Instance` | Обязательный | Индекс в списке объектов от 0 до 1. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can get the unique ID value of any instance from the currently active instance list.

`index` — The index within the instance list from 0 - (instance count - 1).

</details>

[Карточка темы](../Темы/Asset_Management-Instances.md#p-e6b5e9c37b0d) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Instances/instance_id_get.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Instances/instance_id_get.htm)

## instance_nearest

`instance_nearest(x, y, obj)` → `Id.Instance`

**Статус** — Pure=`true`.

Эта функция проверяет все экземпляры объекта данного объекта на предмет того, какая из точек является ближайшей к данной точке x/y.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `x` | `Real` | Обязательный | Место для проверки. |
| `y` | `Real` | Обязательный | Положение у, которое нужно проверить. |
| `obj` | `Asset.GMObject,Constant.All` | Обязательный | Объект для проверки на экземпляр объекта. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will check all the instances of the given object to see which is nearest to the given x/y point.

`x` — The x position to check.

`y` — The y position to check.

`obj` — The object to check for instances of.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ, если объект, осуществляющий запуск кода, имеет тот же индекс объекта, что и проверяемый объект, то он включается в проверку (это включает в себя проверки на основные объекты, если он является также ребенком родителя).
- Если объект не существует, функция возвращает неверный идентификатор объекта, который можно сравнить с noone, но если есть экземпляр объекта, то она возвращает идентификатор ближайшего объекта.

[Карточка темы](../Темы/Asset_Management-Instances.md#p-2ba92cc40b32) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Instances/instance_nearest.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Instances/instance_nearest.htm)

## instance_number

`instance_number(obj)` → `Real`

**Статус** — Pure=`true`.

С помощью функции можно узнать, сколько в комнате есть активных объектов.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `obj` | `Asset.GMObject,Constant.All` | Обязательный | Объект для общего числа образцов объекта. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can find out how many active instances of the specified object exists in the room.

`obj` — The object to total the number of instances of.

</details>

[Карточка темы](../Темы/Asset_Management-Instances.md#p-5ff3a55fe29c) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Instances/instance_number.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Instances/instance_number.htm)

## instance_place

`instance_place(x, y, obj)` → `Id.Instance`

**Статус** — Pure=`true`.

С помощью функции можно проверить положение для столкновения с другим образцом объекта или всеми случайными образцами объекта с помощью маски для обнаружения столкновения объекта, которая запускает код для проверки.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `x` | `Real` | Обязательный | Положение x для проверки на случай объектов. |
| `y` | `Real` | Обязательный | Положение y для проверки на предмет. |
| `obj` | `Id.TileMapElement,Asset.GMObject,Constant.All,Array` | Обязательный | Объект для проверки на экземпляр объекта. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can check a position for a collision with another instance or all instances of an object using the collision mask of the instance that runs the code for the check.

`x` — The x position to check for instances.

`y` — The y position to check for instances.

`obj` — The object to check for instances of.

</details>

**Особенности применения**

- Это сработает в случае точных столкновений, но только в том случае, если будут применяться как пример объекта, так и проверяемый объект с точными масками столкновения, выбранными в противном случае, только для ограничения столкновений в коробке.
- Эта функция возвращает уникальный идентификатор объекта, с которым встретится, или идентификационный элемент карты Тиле, найденный на картоне плитки, но если это не требуется, то использование функции place_meeting().

[Карточка темы](../Темы/Asset_Management-Instances.md#p-fff922ca07b7) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Instances/instance_place.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Instances/instance_place.htm)

## instance_place_list

`instance_place_list(x, y, obj, list, ordered)` → `Real`

**Статус** — Pure=`false`.

С помощью функции можно проверить положение для столкновения со всеми случайными точками объекта с помощью маски для обнаружения столкновения образца объекта, который запускает код для проверки.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `x` | `Real` | Обязательный | Положение x для проверки на случай объектов. |
| `y` | `Real` | Обязательный | Положение y для проверки на предмет. |
| `obj` | `Id.TileMapElement,Asset.GMObject,Constant.All,Array` | Обязательный | Объект для проверки на экземпляр объекта. |
| `list` | `Id.DsList` | Обязательный | Список DS, используемый для хранения идентификаторов коллизий объектов. |
| `ordered` | `Bool` | Обязательный | Следует ли заказывать список по расстоянию (правда) или нет (ложно). |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can check a position for a collision with all instances of an object using the collision mask of the instance that runs the code for the check.

`x` — The x position to check for instances.

`y` — The y position to check for instances.

`obj` — The object to check for instances of.

`list` — The DS list to use to store the IDs of colliding instances.

`ordered` — Whether the list should be ordered by distance (true) or not (false).

</details>

**Особенности применения**

- Когда вы используете это, вы фактически просите GameMaker перенести объект в новое положение, проверить на столкновение, затем отойти назад и сказать вам, какие столкновения были найдены.
- Вы также представляете список DS, так что значения идентификатора любого объекта (или картотек), вступающего в коллекцию вызова объекта, будут добавлены в конец данного списка.
- Функция возвращает количество найденных образцов объектов/карт плиток или 0, если они не найдены.

[Карточка темы](../Темы/Asset_Management-Instances.md#p-58d4edcf6bbd) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Instances/instance_place_list.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Instances/instance_place_list.htm)

## instance_position

`instance_position(x, y, obj)` → `Id.Instance`

**Статус** — Pure=`true`.

С помощью функции можно проверить положение для столкновения с другим объектом или со всеми точками объекта.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `x` | `Real` | Обязательный | Положение x для проверки на случай объектов. |
| `y` | `Real` | Обязательный | Положение y для проверки на предмет. |
| `obj` | `Id.TileMapElement,Asset.GMObject,Constant.All,Array` | Обязательный | Объект для проверки на экземпляр объекта. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can check a position for a collision with another instance or all instances of an object.

`x` — The x position to check for instances.

`y` — The y position to check for instances.

`obj` — The object to check for instances of.

</details>

**Особенности применения**

- Когда вы используете это, вы проверяете одну точку в комнате на предметные ящики или картонные карты.
- Эта функция возвращает идентификатор объекта или картошку плитки, которая впервые обнаружена при столкновении.
- Если вам не нужен идентификатор объекта, то вместо этого вам следует использовать position_meeting().

[Карточка темы](../Темы/Asset_Management-Instances.md#p-a80dccc676a8) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Instances/instance_position.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Instances/instance_position.htm)

## instance_position_list

`instance_position_list(x, y, obj, list, ordered)` → `Real`

**Статус** — Pure=`false`.

С помощью функции можно проверить положение для столкновения со всеми точками объекта другого объекта.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `x` | `Real` | Обязательный | Положение x для проверки на случай объектов. |
| `y` | `Real` | Обязательный | Положение y для проверки на предмет. |
| `obj` | `Id.TileMapElement,Asset.GMObject,Constant.All,Array` | Обязательный | Объект для проверки на экземпляр объекта. |
| `list` | `Id.DsList` | Обязательный | Список DS, используемый для хранения идентификаторов коллизий объектов. |
| `ordered` | `Bool` | Обязательный | Следует ли заказывать список по расстоянию (правда) или нет (ложно). |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can check a position for a collision with all instances of another object.

`x` — The x position to check for instances.

`y` — The y position to check for instances.

`obj` — The object to check for instances of.

`list` — The DS list to use to store the IDs of colliding instances.

`ordered` — Whether the list should be ordered by distance (true) or not (false).

</details>

**Особенности применения**

- Когда вы используете это, вы проверяете одну точку в комнате, и проверка производится с точки зрения ствола, определяемого точками объекта, или с точки зрения маски ступенек объекта, если этот объект имеет точные данные о столкновениях.
- Вы также представляете список DS, так что значения идентификатора любого объекта или картонных карт, которые вступают в коллекцию вызова объекта, будут добавлены в конец данного списка.
- Функция возвращает количество найденных образцов объектов/карт плиток или 0, если они не найдены.

[Карточка темы](../Темы/Asset_Management-Instances.md#p-18c1eff08964) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Instances/instance_position_list.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Instances/instance_position_list.htm)
