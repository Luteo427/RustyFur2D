# Asset Management / Objects

[Все разделы](../Темы.md)

<a id="p-ac9c9a416531"></a>

## Generating Object Events

GameMaker полностью зависит от события, и все действия происходят в результате определенных событий, которые возникают в определенном порядке или в результате конкретного события в рамках игры. Существует ряд различных событий, каждый из которых имеет конкретную задачу или время, и некоторые из них даже разделены на отдельные "под" события.

Разделы страницы — Function Reference, Variable Reference.

Дополнительная информация о событиях содержится в разделе, посвященном объектным событиям.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Objects/Object_Events/Generating_Object_Events.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Objects/Object_Events/Generating_Object_Events.htm)

<a id="p-062f9e7dee1e"></a>

## event_action

Эта переменная считывает индекс осуществляемого в настоящее время действия, начиная с 0 на предыдущих версиях GameMaker. Однако в GameMaker году эта переменная устарела.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Objects/Object_Events/event_action.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Objects/Object_Events/event_action.htm)

<a id="p-37c90bb60cb2"></a>

## event_inherited

Эта функция ссылается на версию объекта. Например, если вы называете это в Step случае obj_B, который является ребенком obj_A, obj_A Step события будут названы в результате этой функции.

[Сигнатура и параметры event_inherited](../API/Asset_Management-Objects.md#event_inherited)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Objects/Object_Events/event_inherited.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Objects/Object_Events/event_inherited.htm)

<a id="p-e1c818c8c642"></a>

## event_number

Эта переменная считывает число события, которое в настоящее время называется, где это число фактически относится к "подсобытию" события, т.е. для этапа события номер события может быть любой из констант ev_step_normal, ev_step_begin или ev_step_end. Для полного перечня констант, которые доступны для конкретных подсобытий, см. event_perform, и если вам нужно знать самое главное событие, вы должны проверить event_type.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Objects/Object_Events/event_number.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Objects/Object_Events/event_number.htm)

<a id="p-db65a10a3ddd"></a>

## event_object

Эта переменная считывает идентификатор объекта, который запускает проверяемое событие.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Objects/Object_Events/event_object.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Objects/Object_Events/event_object.htm)

<a id="p-c0f918dcaad7"></a>

## event_perform

Эта функция будет выполнять код в заданном случае, с заданным аргументом, для объекта, запускающего код. Здесь есть много вариантов, которые позволяют полностью симулировать все возможные события, но заметьте, что это буквально просто исполняет весь код в данном случае; игра не будет изменять ничего, чтобы сделать его срабатывающим вручную.

[Сигнатура и параметры event_perform](../API/Asset_Management-Objects.md#event_perform)

Разделы страницы — Extended Example.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Objects/Object_Events/event_perform.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Objects/Object_Events/event_perform.htm)

<a id="p-dffcd7226dc8"></a>

## event_perform_async

Эта функция используется для выполнения любого из асинхронных мероприятий, предусмотренных в GameMaker году. Вы поставляете Async константу событий (в таблице ниже) и DS Карту, которая будет доступна в названном Async событии в переменной async_load.

[Сигнатура и параметры event_perform_async](../API/Asset_Management-Objects.md#event_perform_async)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Objects/Object_Events/event_perform_async.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Objects/Object_Events/event_perform_async.htm)

<a id="p-aba9f48c60b0"></a>

## event_perform_object

Эта функция работает так же, как event_perform(), за исключением того, что на этот раз вы можете указать события из другого объекта. Здесь есть много вариантов, которые позволяют полностью симуляцию всех возможных событий, но заметьте, что это буквально просто выполняет все коды в случае и игра не будет изменять ничего, чтобы сделать его срабатывающим вручную, например, если вы решите провести клавиатурное пресс-событие, это событие будет спущено, но соответствующий ключ не будет признан как нажатый.

[Сигнатура и параметры event_perform_object](../API/Asset_Management-Objects.md#event_perform_object)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Objects/Object_Events/event_perform_object.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Objects/Object_Events/event_perform_object.htm)

<a id="p-e73d5d10e8d5"></a>

## event_type

Эта переменная, только считываемая, возвращает вид события, который в настоящее время выполняется, и который может быть одной из следующих постоянных:

Полный список констант, связанных с различными событиями, см. event_perform, и если вам нужен номер события (т.е. субсобытие), вы должны проверить event_number.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Objects/Object_Events/event_type.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Objects/Object_Events/event_type.htm)

<a id="p-1b9c71f4775a"></a>

## event_user

С этой функцией вы говорите объекту запускать действия или коды, которые были установлены в одном из 16 определённых событий пользователя. Эти события можно назвать только таким образом, или используя функцию event_perform.

[Сигнатура и параметры event_user](../API/Asset_Management-Objects.md#event_user)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Objects/Object_Events/event_user.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Objects/Object_Events/event_user.htm)

<a id="p-00c9e0768326"></a>

## Objects

В GameMaker году у вас есть объекты, и у вас есть примеры объектов. Объекты по существу являются базовым шаблоном для объекта, и как таковые никогда не присутствуют в комнате непосредственно...

Вы также можете получить доступ к информации о базовом объекте и использовать ее для диктования поведения или изменений в игре.

ВО ВНИМАНИЕ, меняя что-либо об объекте, не изменят ни одного объекта, находящегося в данный момент в зале, только тех, которые созданы после изменения.

TIP Для информации о различиях между идентификатором объекта и идентификатором объекта см.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Objects/Objects.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Objects/Objects.htm)

<a id="p-fe1c8c9240dc"></a>

## object_exists

Эта функция возвращает, является ли указанное значение объектом актива (верно) или нет (ложно). Обратите внимание, что эта проверка для проверки наличия объекта в Asset Browser, а не в игровой комнате.

[Сигнатура и параметры object_exists](../API/Asset_Management-Objects.md#object_exists)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Objects/object_exists.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Objects/object_exists.htm)

<a id="p-5f72f0c866d3"></a>

## object_get_mask

Эта функция будет указывать вам, имеет ли объект, который вы проверяете, индекс маски или нет, и если это так, то она вернет индекс этой маски (который является активом спрайта), или неверный идентификатор изображения (-1), если он не работает.

[Сигнатура и параметры object_get_mask](../API/Asset_Management-Objects.md#object_get_mask)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Objects/object_get_mask.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Objects/object_get_mask.htm)

<a id="p-e56c5511fdd9"></a>

## object_get_name

Эта функция возвращает имя как строку указанного объекта. Это имя указано для объекта в Asset Browser главном окне GameMaker.

[Сигнатура и параметры object_get_name](../API/Asset_Management-Objects.md#object_get_name)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Objects/object_get_name.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Objects/object_get_name.htm)

<a id="p-a1e0714e18cf"></a>

## object_get_parent

Эта функция даст вам предметный индекс любого родителя, который был присвоен указанному объекту, или же возвратит -100, чтобы показать, что объект не имеет назначенного к нему родителя, или -1, если проверяемый объект не существует. Дополнительная информация о родителях приведена в разделе Object Editor.

[Сигнатура и параметры object_get_parent](../API/Asset_Management-Objects.md#object_get_parent)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Objects/object_get_parent.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Objects/object_get_parent.htm)

<a id="p-5324974f7729"></a>

## object_get_persistent

Эта функция покажет вам, был ли объект, который вы проверяете, обозначен как "терпимый" или нет. Устойчивый объект - это объект, который может привести к тому, что любой объект будет перевозиться из комнаты в комнату, если только они не будут явно уничтожены.

[Сигнатура и параметры object_get_persistent](../API/Asset_Management-Objects.md#object_get_persistent)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Objects/object_get_persistent.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Objects/object_get_persistent.htm)

<a id="p-c753d3ecc26e"></a>

## object_get_physics

Эта функция покажет вам, был ли объект, который вы проверяете, обозначен как "физика включена" - в таком случае он возвратит true, или нет - в таком случае он вернется false.

[Сигнатура и параметры object_get_physics](../API/Asset_Management-Objects.md#object_get_physics)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Objects/object_get_physics.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Objects/object_get_physics.htm)

<a id="p-f92e90d1787e"></a>

## object_get_solid

Эта функция будет указывать, был ли объект, который вы проверяете, обозначен как "твердый" или нет. Твердый объект создает специальное столкновение при использовании традиционной системы столкновения (т.е. физический мир отключён).

[Сигнатура и параметры object_get_solid](../API/Asset_Management-Objects.md#object_get_solid)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Objects/object_get_solid.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Objects/object_get_solid.htm)

<a id="p-d5bb48535125"></a>

## object_get_sprite

Эта функция будет указывать вам, имеет ли объект, который вы проверяете, изображение спрайта или нет, и если он делает это, то он возвращает идентификатор к этому спрайте или неверный идентификатор (-1), если он не работает. Обратите внимание, что это не функция объекта в качестве примера!

[Сигнатура и параметры object_get_sprite](../API/Asset_Management-Objects.md#object_get_sprite)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Objects/object_get_sprite.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Objects/object_get_sprite.htm)

<a id="p-1801e4e6c4ed"></a>

## object_get_visible

Эта функция будет указывать вам, был ли объект, который вы проверяете, обозначен как "видимый" (запустить его ничье событие) или нет (не запускает его ничье событие). Обратите внимание, что это не функция объекта.

[Сигнатура и параметры object_get_visible](../API/Asset_Management-Objects.md#object_get_visible)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Objects/object_get_visible.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Objects/object_get_visible.htm)

<a id="p-29be0717093b"></a>

## object_index

Эта переменная считывает ссылку на объект, из которого был создан объект. Это не то же самое, что имя объекта, которое является струной и может быть найдено с использованием object_get_name(), поскольку эта функция возвращает идентификатор, который является уникальным значением, которое GameMaker присваивает каждому объекту во время создания.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Objects/object_index.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Objects/object_index.htm)

<a id="p-d8a0d3582f6e"></a>

## object_is_ancestor

Функция служит для проверки объекта и определения того, является ли он предком другого объекта. Таким образом, оба аргумента должны быть индексами объекта, а не идентификаторами объекта, и первый из них всегда является объектом, который вы хотите выяснить, является ли он ребенком второго аргумента, который всегда является объектом, который хочет проверить как предок (родитель).

[Сигнатура и параметры object_is_ancestor](../API/Asset_Management-Objects.md#object_is_ancestor)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Objects/object_is_ancestor.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Objects/object_is_ancestor.htm)

<a id="p-43d823669368"></a>

## object_set_mask

С помощью функции можно установить индекс маски конкретного объекта (более подробную информацию о масках см. The Object Editor). Это означает, что все образцы объекта, созданные после изменения маски, будут созданы с помощью этой новой маски, в то время как объекты, уже находящиеся в комнате, не будут затронуты.

[Сигнатура и параметры object_set_mask](../API/Asset_Management-Objects.md#object_set_mask)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Objects/object_set_mask.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Objects/object_set_mask.htm)

<a id="p-36dad27dd962"></a>

## object_set_persistent

С помощью функции можно установить стойкость конкретного объекта. Устойчивый объект "перевозится" из комнаты в комнату и сохраняет свои свойства в любое время (более подробную информацию о стойкости см. в разделе Object Editor).

[Сигнатура и параметры object_set_persistent](../API/Asset_Management-Objects.md#object_set_persistent)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Objects/object_set_persistent.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Objects/object_set_persistent.htm)

<a id="p-d6f5487814ea"></a>

## object_set_solid

С помощью функции можно пометить конкретный объект как твердый или нет (более подробную информацию о "твердом" флаге см. в разделе Object Editor). Это означает, что все объекты, созданные после изменения твердого объекта, будут созданы в этом новом состоянии, в то время как объекты, которые уже находятся в комнате, не могут быть затронуты.

[Сигнатура и параметры object_set_solid](../API/Asset_Management-Objects.md#object_set_solid)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Objects/object_set_solid.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Objects/object_set_solid.htm)

<a id="p-520c35ee6f46"></a>

## object_set_sprite

С помощью функции можно установить индекс спрайтного изображения конкретного объекта. Это означает, что все примеры объекта, созданные после изменения sprite_index, будут созданы с помощью этого нового sprite_index, в то время как объекты, которые уже находятся в комнате, не могут быть затронуты.

[Сигнатура и параметры object_set_sprite](../API/Asset_Management-Objects.md#object_set_sprite)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Objects/object_set_sprite.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Objects/object_set_sprite.htm)

<a id="p-39c638a8593b"></a>

## object_set_visible

С помощью функции можно пометить конкретный объект как видимый или нет (более подробную информацию о "видимом" флаге см. в разделе Object Editor). Это означает, что все образцы объекта, созданные после изменения видимого, будут созданы с помощью этого нового состояния, в то время как объекты, которые уже находятся в комнате, не могут быть затронуты.

[Сигнатура и параметры object_set_visible](../API/Asset_Management-Objects.md#object_set_visible)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Objects/object_set_visible.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Objects/object_set_visible.htm)
