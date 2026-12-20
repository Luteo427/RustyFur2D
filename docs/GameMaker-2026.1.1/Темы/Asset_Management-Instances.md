# Asset Management / Instances

[Все разделы](../Темы.md)

<a id="p-e647a54a4819"></a>

## Deactivating Instances

GameMaker предлагает вам возможность "отключить" примеры объекта, чтобы они больше не обрабатывались каким-либо образом. Технически они больше не существуют, кроме как в качестве указателя в самом процессе деактивации, что означает, что отключённый экземпляр объекта не может быть манипулирован или изменен каким-либо образом до тех пор, пока он не будет вновь активирован.

Разделы страницы — Function Reference, Instance Activation, Instance Deactivation.

Таким образом, эти функции должны использоваться с большой осторожностью, поскольку они могут создавать проблемы, когда они не используются надлежащим образом, особенно в случае устойчивых объектов, так как стойкий объект, который был отключен, не будет перенесен в следующую комнату, если только он не будет вновь активирован (эффективно удален из игры).

Обратите внимание также на то, что активация и деактивация не являются мгновенными, и экземпляр объекта, который изменился таким образом, не будет считаться активным/неактивным до конца события, в котором была названа функция.

Обычно нет необходимости деактивировать объекты на каждом шагу игры, и это может вызвать проблемы в вашей игре.

Если вы отключаете объектный пример в начале комнаты (т.е. из кода создания комнаты, или из объекта Create события объекта в комнате), все объектные примеры, помещаемые в комнате с Room Editor, будут по-прежнему проходить Create, прежде чем быть отключены.

Деактивация объектов, в которых была включена физика, не остановит их фиксаторы от взаимодействия в рамках физики. Для этого вы должны установить их phy_active переменную на true или false, когда вы активируете/деактивируете объект.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Instances/Deactivating_Instances/Deactivating_Instances.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Instances/Deactivating_Instances/Deactivating_Instances.htm)

<a id="p-b1b455600a1f"></a>

## instance_activate_all

С помощью функции можно указать GameMaker, чтобы активировать все случаи, которые ранее были отключены в помещении. Обратите внимание, что активация не является мгновенной, и объект, который был активирован таким образом, не будет считаться активным до конца события, когда была названа функция.

[Сигнатура и параметры instance_activate_all](../API/Asset_Management-Instances.md#instance_activate_all)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Instances/Deactivating_Instances/instance_activate_all.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Instances/Deactivating_Instances/instance_activate_all.htm)

<a id="p-4ff344fa473f"></a>

## instance_activate_layer

С помощью функции можно активировать слой, который был отключен ранее. Вы должны предоставить идентификатор слоя, который может быть либо именем слоя, записанным в редакторе кода (в виде строки), либо фактическим идентификатором слоя, возвращенным layer_create, и все деактивированные примеры объекта на этом слое снова активируются.

[Сигнатура и параметры instance_activate_layer](../API/Asset_Management-Instances.md#instance_activate_layer)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Instances/Deactivating_Instances/instance_activate_layer.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Instances/Deactivating_Instances/instance_activate_layer.htm)

<a id="p-dafd64876a44"></a>

## instance_activate_object

С помощью функции можно активировать один экземпляр объекта или все экземпляры объекта конкретного объекта из всех тех, которые были отключены ранее. Обратите внимание, что если вы отключили экземпляр объекта или объект, который был обозначен как &amp;quot; стойкий &amp;quot; , то вам придется вновь активировать его с этой функцией до смены комнаты, в противном случае он не будет перенесен и будет выброшен.

[Сигнатура и параметры instance_activate_object](../API/Asset_Management-Instances.md#instance_activate_object)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Instances/Deactivating_Instances/instance_activate_object.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Instances/Deactivating_Instances/instance_activate_object.htm)

<a id="p-7f18bb1dff55"></a>

## instance_activate_region

С помощью функции можно определить область в комнате для активации объектов, которые ранее были отключены. Эта область может быть обозначена как «внутренняя» или «внешняя», как показано на следующем рисунке:

[Сигнатура и параметры instance_activate_region](../API/Asset_Management-Instances.md#instance_activate_region)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Instances/Deactivating_Instances/instance_activate_region.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Instances/Deactivating_Instances/instance_activate_region.htm)

<a id="p-4ded484d18db"></a>

## instance_deactivate_all

Эта функция отключит все экземпляры объекта, которые находятся в комнате в момент запуска кода. Это может включать экземпляр объекта, запускающий код, если значок установлен на false, но обычно вы хотите, чтобы этот экземпляр объекта был активирован, и в этом случае знаменатель должен быть установлен на true.

[Сигнатура и параметры instance_deactivate_all](../API/Asset_Management-Instances.md#instance_deactivate_all)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Instances/Deactivating_Instances/instance_deactivate_all.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Instances/Deactivating_Instances/instance_deactivate_all.htm)

<a id="p-4b5e1e82bab6"></a>

## instance_deactivate_layer

С помощью функции можно деактивировать все примеры объекта, отнесенные к конкретному слою. Вы должны предоставить идентификатор слоя, который может быть либо именем слоя, записанным в редакторе кода (в виде строки), либо фактическим идентификатором слоя, возвращенным на layer_create, и отметить, что вы можете деактивировать только уровни объекта с этой функцией.

[Сигнатура и параметры instance_deactivate_layer](../API/Asset_Management-Instances.md#instance_deactivate_layer)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Instances/Deactivating_Instances/instance_deactivate_layer.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Instances/Deactivating_Instances/instance_deactivate_layer.htm)

<a id="p-01bb2ba73073"></a>

## instance_deactivate_object

С помощью функции можно деактивировать один экземпляр объекта или все экземпляры объекта конкретного объекта из всех тех, которые были активированы ранее. Обратите внимание, что если вы отключили экземпляр объекта или объект, который был обозначен как &amp;lt; &amp;lt; стойкий &amp;gt; &amp;gt; , то вам нужно будет вновь реактивировать его с функцией instance_activate_object до смены комнаты, в противном случае он не будет перенесен и будет выброшен.

[Сигнатура и параметры instance_deactivate_object](../API/Asset_Management-Instances.md#instance_deactivate_object)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Instances/Deactivating_Instances/instance_deactivate_object.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Instances/Deactivating_Instances/instance_deactivate_object.htm)

<a id="p-02bf4d30c2af"></a>

## instance_deactivate_region

С помощью функции можно определить область в помещении для деактивации ранее активированных объектов. Эта область может быть обозначена как "внутренняя" или "внешняя", как показано на следующем рисунке:

[Сигнатура и параметры instance_deactivate_region](../API/Asset_Management-Instances.md#instance_deactivate_region)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Instances/Deactivating_Instances/instance_deactivate_region.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Instances/Deactivating_Instances/instance_deactivate_region.htm)

<a id="p-9de445d61895"></a>

## Built-In Instance Variables

Когда вы создаёте новый объект, он приходит с некоторыми переменными, уже инициализированными по умолчанию значениями. Эти переменные мы называем переменными объекта, так как они будут созданы для каждого объекта, который вы будете размещать объект в игровых комнатах, и как только будет создан объект, значения этих переменных являются уникальными для этого объекта и только для объекта.

Разделы страницы — General Variables, Movement And Position, Object Properties, Paths, Timelines, Sequences, Physics.

Большинство переменных объектов можно установить и прочитать, что позволяет изменить свойства и поведение объекта, просто подстраивая значение определенной переменной - вы можете предотвратить рисование объекта, например, просто установив видимую встроенную переменную до false.

Эти переменные относятся к свойствам объектов общего назначения:

ВО ВРЕМЯ, если объект в последовательности, некоторые из этих переменных - image_xscale / image_yscale / image_angle / x / y - будут переписаны, когда последовательность обновляет каждый шаг после начала игры.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Instances/Instance_Variables/Instance_Variables.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Instances/Instance_Variables/Instance_Variables.htm)

<a id="p-7b7ba3b6b8a3"></a>

## alarm

Этот 1-мерный массив используется для получения текущего значения для любых напоминаний, которые может иметь объект, или он может быть использован для установки этих напоминаний. В каждом случае объекта встроено 12 напоминаний, и каждый из них имеет свое собственное событие, которое будет запущено, когда эта переменная достигнет 0.

Разделы страницы — Holds.

Напоминание отсчитывается в начале каждого этапа, после события Begin Step, но до главного события Step и до того, как что-либо будет сделано для кадра.

Следует отметить, что сигнализация не завершена, когда она достигает 0 (хотя событие было запущено), как следующий шаг, она будет идти до -1, так что если вам нужно остановить сигнализацию по какой-либо причине, вы должны установить значение его массива на -1, а не 0.

ПРИМЕЧАНИЕ Сигнализация без действий или кода не будет включена, однако даже с комментариями и без кода сигнализация отсчитывается.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Instances/Instance_Variables/alarm.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Instances/Instance_Variables/alarm.htm)

<a id="p-e3838727de5a"></a>

## collision_space

Эта встроенная переменная возвращает пространство столкновения, в котором находится объект. Это будет один из следующих элементов энциклопедии:

Это сказывается на проверках на столкновение, проводимых в пределах объекта, поскольку объект может вступать в коллизию только с образцами объекта в одном и том же пространстве.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Instances/Instance_Variables/collision_space.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Instances/Instance_Variables/collision_space.htm)

<a id="p-d4d679c760ea"></a>

## depth

Эта встроенная переменная хранит глубину объекта.

Разделы страницы — Usage Notes.

Обычно вам не нужно использовать эту переменную, так как вы должны устанавливать случайные примеры объекта для добавления в дискретные слои, которые, в свою очередь, установлены на конкретную глубину, но это может быть, что вы хотите изменить глубину объекта, используя это значение, и в этом случае будет создан "временный слой" специально для объектного примера на данной глубине.

В GameMaker году, чем ниже значение глубины для объекта, будет нарисовано "ближе к камере", тогда как более высокое значение глубины означает, что объект будет нарисован "вдали от камеры", т.е. -1000 наверху -100, который нарисован сверху 0, и так далее.

Пример сортировки на глубине: Обратите внимание, что примеры объекта с одинаковой глубиной могут быть нарисованы выше или ниже друг друга независимо от того, как они появляются в Room Editor.

Если вы попытаетесь нарисовать что-то на глубине, близкой к максимальной глубине и минимальной глубине, то их не следует набирать из-за неточностей, внесенных в расчеты.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Instances/Instance_Variables/depth.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Instances/Instance_Variables/depth.htm)

<a id="p-18c3c25247b1"></a>

## direction

Эта встроенная переменная сохраняет направление объекта.

Все примеры объекта в GameMaker году имеют определенные "встроенные" свойства, которые вы можете использовать и установить для регулирования того, как они выглядят и ведут себя. Направление является одним из этих свойств и может быть использовано для определения направления движения объекта в случае, когда он имеет скорость, не являющуюся 0.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Instances/Instance_Variables/direction.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Instances/Instance_Variables/direction.htm)

<a id="p-672dc6c48587"></a>

## friction

Эта встроенная переменная сохраняет трение объекта.

Для замедления сигнала объекта с течением времени может использоваться трение, если скорость не равна нулю.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Instances/Instance_Variables/friction.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Instances/Instance_Variables/friction.htm)

<a id="p-314f57212c41"></a>

## gravity

Гравитация - это одна из "встроенных" переменных, у всех случайных объектов, и когда они установлены, будет применяться постоянная сила в gravity_direction примере объекта, что влияет как на скорость объекта, так и на направление. Обратите внимание, что гравитация является кумулятивной силой и ускоряет объект, если вы решите не ограничивать конечную скорость, и обычно вы устанавливаете эту переменную на небольшие десятичные значения, как 0,01.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Instances/Instance_Variables/gravity.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Instances/Instance_Variables/gravity.htm)

<a id="p-c294210b7383"></a>

## gravity_direction

Гравитация_направление является одним из свойств "встроенного" во всех случаях и может использоваться для определения направления движения, когда гравитация в случаях превышает 0.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Instances/Instance_Variables/gravity_direction.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Instances/Instance_Variables/gravity_direction.htm)

<a id="p-651d5d85f061"></a>

## hspeed

hspeed - это одно из "встроенных" свойств, которые все объекты имеют и определяют горизонтальную скорость движения (на протяжении оси x) объекта в пикселях на ступень. Таким образом, hspeed 3 означает 3 пикселей движения вправо (+x) каждой ступеньки, а hspoice -3 будет означать 3 пикселя движения влево (-x) каждой ступеньки.

Следует отметить, что если установить переменные скорости и/или направления, то значение h-скорости будет автоматически обновляться с учетом этих изменений, и аналогичным образом изменение значения h-скорости также повлияет на значения скорости и направления движения.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Instances/Instance_Variables/hspeed.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Instances/Instance_Variables/hspeed.htm)

<a id="p-37cab76d4f4f"></a>

## id

Эта переменная содержит уникальный идентификатор объекта.

Каждый экземпляр объекта, который вы создаете - либо посредством кода, либо путем добавления его в комнату в Room Editor, получает идентификатор, который используется для идентификации объекта, и переменный идентификатор - это то, что вы можете использовать для ссылки на него.

ПРИМЕЧАНИЕ Значение этой переменной отличается от массива instance_id, который содержит все идентификаторы всех действующих в настоящее время объектов.

В вашем коде можно прямо указать примеры объектов, которые вы добавляете в комнату в Room Editor, через имя, данное здесь (например, inst_3FFB2F7A).

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Instances/Instance_Variables/id.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Instances/Instance_Variables/id.htm)

<a id="p-7cbb45f0fbaf"></a>

## layer

Эта встроенная переменная создается для каждого случая объекта в комнате и содержит идентификатор слоя, которому присвоен объект.

Значение может быть использовано при выполнении функций типа layer_get_depth или может быть изменено для перевода объекта в другой слой, но заметьте, что если присвоенный слой не существует в текущей комнате, вы получите ошибку, которая заставит вашу игру закрыться.

ИМПОРТЕНТ Если вы создали объект-образец с использованием функции instance_create_depth или вручную изменили глубину переменной, слой, приданный объекту, становится «управляемым» слоем, который GameMaker контролируется и управляется автоматически. В этих случаях переменная слоя содержит неверный идентификатор слоя (-1).

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Instances/Instance_Variables/layer.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Instances/Instance_Variables/layer.htm)

<a id="p-4738026aef0a"></a>

## on_ui_layer

Эта встроенная переменная создается для каждого случая в комнате и хранится независимо от того, помещается ли эта кадр на слое UI (верный) или нет (ложный). Вы можете проверить конкретный тип слоя UI, назвав столкновение_пространство.

Здесь проставляется линия кода для всех объектов в комнате.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Instances/Instance_Variables/on_ui_layer.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Instances/Instance_Variables/on_ui_layer.htm)

<a id="p-bc99888cd349"></a>

## persistent

Эту переменную можно прочесть, чтобы выяснить, обозначен ли объект как стойкий или нет, или он может использовать для определения стойкости true (устойчивый) или false (неустойчивый) для объекта.

Разделы страницы — Usage Notes.

Устойчивый экземпляр объекта — это случай, который будет «перевезен» из комнаты в комнату, что означает (например), что он должен быть создан только один раз в начале игры и будет присутствовать во всех других комнатах.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Instances/Instance_Variables/persistent.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Instances/Instance_Variables/persistent.htm)

<a id="p-a7ab05f043da"></a>

## solid

Пример объекта может быть обозначен как твердый через свойства объекта в Object Editor или путем изменения значения этой встроенной переменной. Если твердое вещество установлено на true, то при обнаружении столкновения случай столкновения автоматически возвращается в положение, которое он находился на этапе, предшествующем столкновению (и затем любой код или действия осуществляются в момент столкновения).

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Instances/Instance_Variables/solid.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Instances/Instance_Variables/solid.htm)

<a id="p-2788cb811922"></a>

## speed

Эта встроенная переменная сохраняет скорость объекта в пикселях на шаг.

Все примеры объектов в GameMaker имеют определенные "встроенные" свойства, которые вы можете использовать и установить, как они выглядят и ведут себя. Скорость является одним из этих свойств и определяет, сколько пикселей объект будет перемещать каждый шаг.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Instances/Instance_Variables/speed.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Instances/Instance_Variables/speed.htm)

<a id="p-ae3bb6e5330d"></a>

## visible

Объект может быть обозначен как видимый или невидимый путем установки этой переменной на true (видимый) или false (невидимый).

Это работает, давая указание GameMaker пропустить Draw события для этого объекта, поэтому необходимо проявлять осторожность при использовании этого, поскольку это означает, что код, установленный ни в одном из Draw событий, не будет запущен, пока объект не будет виден.

ПРИМЕЧАНИЕ Во время Draw события эта переменная станет только считываемой, и попытка изменить ее приведет к смертельной ошибке.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Instances/Instance_Variables/visible.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Instances/Instance_Variables/visible.htm)

<a id="p-c0d9f8ac9d8b"></a>

## vspeed

Скорость является одной из "встроенных" свойств, которые все объекты имеют и определяют скорость вертикального перемещения (по оси y) объекта в пикселях на ступень. Таким образом, скорость 3 означает 3 пикселей движения вниз (+y) каждая ступень, а скорость - 3 пикселей движения наверх (-y) каждой ступеньки.

Следует отметить, что если установить переменные скорости и/или направления, то значение скорости будет автоматически обновляться с учетом этих изменений, и аналогичным образом изменение значения скорости также повлияет на значения скорости и направления движения.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Instances/Instance_Variables/vspeed.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Instances/Instance_Variables/vspeed.htm)

<a id="p-32a66fae322a"></a>

## x

Х значение объекта является горизонтальным положением в данном помещении, измеряемым в пикселях. Это значение может быть либо 0, плюс или минус, где 0 - левая сторона комнаты и двигающаяся правая увеличивается x, перемещение налево уменьшает x (отрицательное значение для x означает, что объект вышел за левую сторону комнаты).

Закрепляя значения x (и y) вы можете сделать, чтобы объект прыгнул вокруг комнаты в положение, которое вы выбираете, или вы можете добавить и вычитать их меньшим количеством, чтобы создать иллюзию движения без использования встроенных функций скорости и направления.

Для объектов, размещенных на слое UI, он не будет находиться в комнатном пространстве и вместо этого будет находиться на слое GUI или порту просмотра в зависимости от настройки UI слоя "Game View".

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Instances/Instance_Variables/x.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Instances/Instance_Variables/x.htm)

<a id="p-f5305f7f4844"></a>

## xprevious

Эта встроенная переменная возвращает предыдущее x положение для примера объекта. Эта переменная будет установлена на текущее x положение, когда объект создан и непосредственно перед началом события Begin Step, но она также может быть установлена через код в любое время, что означает, что вы можете дать ей своё собственное значение, если это необходимо.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Instances/Instance_Variables/xprevious.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Instances/Instance_Variables/xprevious.htm)

<a id="p-e4f61878eca6"></a>

## xstart

Эта переменная сохраняет первоначальное x положение объекта, когда он впервые создан в комнате. Это не только переменная для чтения, и ее можно установить и прочитать.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Instances/Instance_Variables/xstart.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Instances/Instance_Variables/xstart.htm)

<a id="p-fc4d8bae80d7"></a>

## y

Значение y объекта является вертикальным положением в данном помещении, измеряемым в пикселях. Это значение может быть либо 0, плюс или минус, где 0 является верхом комнаты и движение вниз увеличивается y, повышая значение y (отрицательное значение для y означает, что объект вышел за верхнюю часть комнаты).

Закрепляя значения y (и x) вы можете сделать, чтобы объект прыгнул вокруг комнаты в положение, которое вы выбираете, или вы можете добавить и вычитать их меньшим количеством, чтобы создать иллюзию движения без использования встроенных функций скорости и направления.

Для объектов, размещенных на слое UI, он не будет находиться в комнатном пространстве и вместо этого будет находиться на слое GUI или порту просмотра в зависимости от настройки UI слоя "Game View".

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Instances/Instance_Variables/y.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Instances/Instance_Variables/y.htm)

<a id="p-9837cbc2c206"></a>

## yprevious

Эта встроенная переменная возвращает предыдущее положение y для примера объекта. Эта переменная будет установлена к текущему положению x, когда объект создан и непосредственно перед началом события Begin Step, но она также может быть установлена через код в любое время, что означает, что вы можете дать ей своё собственное значение, если это необходимо.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Instances/Instance_Variables/yprevious.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Instances/Instance_Variables/yprevious.htm)

<a id="p-e691b034146b"></a>

## ystart

Эта переменная сохраняет исходное положение y объекта, когда он впервые создан в комнате. Это не только переменная считывания, и она может быть установлена так же, как и читатель.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Instances/Instance_Variables/ystart.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Instances/Instance_Variables/ystart.htm)

<a id="p-407592182b43"></a>

## Instances

Случайы создаются из объектов, и после их создания они могут быть изменены, манипулированы и уничтожены с помощью GML-кода и GML Visual Activities. На этой странице перечислены основные функции, связанные с примерами, которые имеются в GameMaker.

Разделы страницы — Creating Instances, Deactivating Instances, Objects vs. Instances, Function Reference, General, Alarms, Variable Reference, Global, Instance.

Вы можете создать объектный пример объекта несколькими способами:

У вас также есть возможность деактивировать объект-образцы, что означает, что они не будут обрабатывать ни одно из своих событий, хотя они все еще будут существовать в игре.

Общее различие между использованием идентификаторов объекта и примеров объекта в функциях см.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Instances/Instances.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Instances/Instances.htm)

<a id="p-31b57c85cdb2"></a>

## alarm_get

Эта функция может использоваться для получения текущего значения данного напоминания. Вы подаете номер напоминания с 0 до 11, и эта функция возвращает значение, которое в настоящее время включено.

[Сигнатура и параметры alarm_get](../API/Asset_Management-Instances.md#alarm_get)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Instances/alarm_get.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Instances/alarm_get.htm)

<a id="p-65cf45e2e430"></a>

## alarm_set

Эта функция может использоваться для установки напоминания. Вы подаете номер напоминания с 0 до 11, а затем значение для установки напоминания.

[Сигнатура и параметры alarm_set](../API/Asset_Management-Instances.md#alarm_set)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Instances/alarm_set.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Instances/alarm_set.htm)

<a id="p-57c639fd8408"></a>

## instance_change

ВРЕМЕННОЕ ПОВРЕЖДЕНИЕ Начиная с GameMaker 2024.14, эта функция депретируется и может использоваться только в том случае, если включена "Allow instance_change" в разделе "Ухудшенное поведение". Вместо этого рекомендуется использовать instance_destroy и instance_create_layer (или instance_create_depth) для замены существующего объекта на объектный пример нового объекта.

[Сигнатура и параметры instance_change](../API/Asset_Management-Instances.md#instance_change)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Instances/instance_change.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Instances/instance_change.htm)

<a id="p-e372aae8d6d1"></a>

## instance_copy

Эта функция "колоны" - объектный пример, так как это создаст новую версию объекта, запускающего код в том же положении.

[Сигнатура и параметры instance_copy](../API/Asset_Management-Instances.md#instance_copy)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Instances/instance_copy.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Instances/instance_copy.htm)

<a id="p-a9bfad589552"></a>

## instance_count

С этой считываемой только переменной вы можете получить число всех активных объектов, которые находятся в комнате. Это будет включать экземпляр объекта, который управляет кодом, но не включает те экземпляры объекта, которые были отключены с помощью случайных функций объекта.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Instances/instance_count.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Instances/instance_count.htm)

<a id="p-16cffcd02a70"></a>

## instance_create_depth

С помощью функции можно создать новый экземпляр объекта в любой конкретной точке комнаты и в указанной глубине. Глубина может быть любой величиной, где внизу глубины будут нарисованы элементы, относящиеся к камере, и чем выше глубина дальше, тем дальше, так что объект на глубине -200 будет нарисован над объектом на глубине +300 (например).

[Сигнатура и параметры instance_create_depth](../API/Asset_Management-Instances.md#instance_create_depth)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Instances/instance_create_depth.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Instances/instance_create_depth.htm)

<a id="p-bbf059ad347f"></a>

## instance_create_layer

С помощью функции можно создать новый экземпляр объекта в любой конкретной точке комнаты и на указанном слое. Слой может быть идентифицирован с помощью идентификатора слоя (в ответ на функцию layer_create) или по имени слоя (в качестве строки, например "instance_layer"), как он определен в Room Editor.

[Сигнатура и параметры instance_create_layer](../API/Asset_Management-Instances.md#instance_create_layer)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Instances/instance_create_layer.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Instances/instance_create_layer.htm)

<a id="p-40e5627e3282"></a>

## instance_destroy

Вы называете эту функцию, когда вы хотите "уничтожить" объектный пример, обычно запуская взрывное событие, а также Clean Up событие. Это удаляет его из комнаты до возобновления работы комнаты (если комната не является постоянной).

[Сигнатура и параметры instance_destroy](../API/Asset_Management-Instances.md#instance_destroy)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Instances/instance_destroy.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Instances/instance_destroy.htm)

<a id="p-c42d3a002018"></a>

## instance_exists

Эта функция может быть использована двумя способами в зависимости от того, что вы хотите проверить. Вы можете дать ей индекс объекта для проверки, и в этом случае эта функция возвратит true, если в данной комнате существует какой-либо активный объект или вы также можете предоставить ему идентификатор объекта, и в этом случае эта функция будет возвращена true, если этот конкретный экземпляр объекта существует и активирован в текущей комнате.

[Сигнатура и параметры instance_exists](../API/Asset_Management-Instances.md#instance_exists)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Instances/instance_exists.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Instances/instance_exists.htm)

<a id="p-e93468c7bca8"></a>

## instance_find

Все примеры объекта имеют уникальный идентификатор (id), который может быть использован для изменения и манипулирования ими во время игры, но вы не всегда можете знать, что является идентификатором для конкретного объекта, и поэтому эта функция может помочь, как вы можете использовать его для итерации через все из них, чтобы найти то, что вам нужно. Вы указываете объект, который вы хотите найти образец объекта и число, и если есть объект в этом положении в списке объекта, то функция возвращает идентификатор объекта, и если нет, то функция возвращает специальный ключевые слова noone.

[Сигнатура и параметры instance_find](../API/Asset_Management-Instances.md#instance_find)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Instances/instance_find.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Instances/instance_find.htm)

<a id="p-ccfdea69166b"></a>

## instance_furthest

Эта функция проверяет все экземпляры объекта данного объекта, с тем чтобы убедиться в том, что он наиболее удален от данной точки x/y. Все проверки проводятся от указанной точки x/y до точки происхождения (положение x/y) объекта.

[Сигнатура и параметры instance_furthest](../API/Asset_Management-Instances.md#instance_furthest)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Instances/instance_furthest.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Instances/instance_furthest.htm)

<a id="p-c6ba22037336"></a>

## instance_id

Эта переменная считывается только как массив, который содержит идентификаторы всех активных объектов в комнате. Это означает, что если вы использовали любую из функций объекта, Deactivate те случайные экземпляры объекта, которые были отключены, не будут включены в этот массив.

Поскольку вы не можете пропустить array_length для этой функции, используйте instance_number(все), чтобы получить число объектов в комнате.

ПРИМЕЧАНИЕ Эта переменная не содержит реального массива GML, так что вы не можете пропустить какие-либо функции массива на ней или сериалировать его (перенумеровать в строки). Единственная операция, которую вы можете пропустить на ней, это доступ к значению в индексе с синтаксисом instance_id.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Instances/instance_id.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Instances/instance_id.htm)

<a id="p-e6b5e9c37b0d"></a>

## instance_id_get

С помощью функции можно получить уникальный идентификатор любого объекта из текущего списка активных объектов. Вы даете индекс в списке объектов для получения идентификатора и функция возвращает значение для хранения в переменной.

[Сигнатура и параметры instance_id_get](../API/Asset_Management-Instances.md#instance_id_get)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Instances/instance_id_get.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Instances/instance_id_get.htm)

<a id="p-2ba92cc40b32"></a>

## instance_nearest

Эта функция проверяет все экземпляры объекта данного объекта, с тем чтобы убедиться в том, что он находится ближе всего к данной точке x/y. Все проверки проводятся от указанной точки x/y до точки происхождения (положение x/y) объекта, указанного в пункте x.

[Сигнатура и параметры instance_nearest](../API/Asset_Management-Instances.md#instance_nearest)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Instances/instance_nearest.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Instances/instance_nearest.htm)

<a id="p-5ff3a55fe29c"></a>

## instance_number

С помощью функции можно узнать, сколько в комнате активных вариантов объекта. При проверке этой функции, если объект является родителем, все детские объекты будут также включены в значение возврата, а также отметить, что те экземпляры объекта, которые были отключены с функцией объекта, не будут включены в эту проверку.

[Сигнатура и параметры instance_number](../API/Asset_Management-Instances.md#instance_number)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Instances/instance_number.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Instances/instance_number.htm)

<a id="p-fff922ca07b7"></a>

## instance_place

С помощью функции можно проверить положение для столкновения с другим объектом, или все случайные экземпляры объекта с помощью маски для обнаружения столкновения объекта, которая запускает код для проверки. Когда вы используете это, вы фактически просите GameMaker перенести образец объекта в новое положение, проверить на столкновение, вернуться назад и сказать, было ли найдено столкновение или нет.

[Сигнатура и параметры instance_place](../API/Asset_Management-Instances.md#instance_place)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Instances/instance_place.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Instances/instance_place.htm)

<a id="p-58d4edcf6bbd"></a>

## instance_place_list

С помощью функции можно проверить положение для столкновения со всеми случайными точками объекта (или карточкой плитки) с помощью маски для обнаружения столкновения образца объекта, который управляет кодом.

[Сигнатура и параметры instance_place_list](../API/Asset_Management-Instances.md#instance_place_list)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Instances/instance_place_list.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Instances/instance_place_list.htm)

<a id="p-a80dccc676a8"></a>

## instance_position

С помощью функции можно проверить положение для столкновения с другим объектом или со всеми точками объекта.

[Сигнатура и параметры instance_position](../API/Asset_Management-Instances.md#instance_position)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Instances/instance_position.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Instances/instance_position.htm)

<a id="p-18c1eff08964"></a>

## instance_position_list

С помощью функции можно проверить положение для столкновения со всеми объектами другого объекта или картонных плиток.

[Сигнатура и параметры instance_position_list](../API/Asset_Management-Instances.md#instance_position_list)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Instances/instance_position_list.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Instances/instance_position_list.htm)
