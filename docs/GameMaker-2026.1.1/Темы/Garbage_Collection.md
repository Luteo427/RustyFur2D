# Garbage Collection

[Все разделы](../Темы.md)

<a id="p-5a4e67483add"></a>

## Garbage Collection

Автоматическое управление памятью GameMaker существует потому, что методы могут передаваться на стопке и оставаться незамеченными, так же как и штрукты и некоторые другие вещи, что, в свою очередь, вызвало бы утечку памяти, если бы они не были "очищены" каким-то образом.

Разделы страницы — Function Reference, Garbage Collection, Weak References.

Здесь появляется автоматический менеджер памяти, и он будет работать на заднем плане игры, собирая все, что было снято, и поддерживая оптимальное использование памяти.

Когда мы говорим о том, что к чему-то отсылают, мы обычно отсылаем к любой struct или функции, которая не связана (это должно быть не напрямую, а через цепочку других переменных) с глобальной переменной или переменной объекта.

Следует также отметить, что функции, определенные в сценариях в МОД, не собираются, поскольку они имплицитно становятся глобальными.

ПРИМЕЧАНИЕ: Просьба учесть, что такие вещи, как поверхности, структуры данных, буферы и другие динамические ресурсы, не являются мусором, собранным и имеющим свои собственные функции уничтожения для очистки связанной с ними памяти. Как правило, если что-либо, что вы создаете в режиме эксплуатации, имеет функцию уничтожения, тогда это не будет мусором, и вам придется самостоятельно заниматься этим.

IMPORTANT на целевой платформе HTML5 сбор мусора осуществляется двигателем JavaScript, и поэтому ни одна из перечисленных ниже функций не повлияет на его функционирование, а функция gc_get_stats возвратит 0 для всех полей.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Garbage_Collection/Garbage_Collection.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Garbage_Collection/Garbage_Collection.htm)

<a id="p-5d91e934276f"></a>

## gc_collect

С помощью функции можно активировать автоматический менеджер памяти, принуждая его работать в конце текущего рама (шага). Стоит отметить, что автоматический менеджер памяти не должен быть активирован, чтобы это сработало.

[Сигнатура и параметры gc_collect](../API/Garbage_Collection.md#gc_collect)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Garbage_Collection/gc_collect.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Garbage_Collection/gc_collect.htm)

<a id="p-6815b1944756"></a>

## gc_enable

С помощью функции можно включить или отключить автоматический менеджер памяти. Вызов функции с true, как это позволяет аргумент, и использование false отключает её (не рекомендуется).

[Сигнатура и параметры gc_enable](../API/Garbage_Collection.md#gc_enable)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Garbage_Collection/gc_enable.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Garbage_Collection/gc_enable.htm)

<a id="p-1d44ed5378a3"></a>

## gc_get_stats

С помощью функции можно получить информацию о текущем состоянии автоматического управления памятью. Функция возвращает struct, который будет иметь следующие переменные члена (отметим, что "объекты" здесь означают все, что может быть собрано мусором, а не общие объекты, как определено в Asset Browser):

[Сигнатура и параметры gc_get_stats](../API/Garbage_Collection.md#gc_get_stats)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Garbage_Collection/gc_get_stats.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Garbage_Collection/gc_get_stats.htm)

<a id="p-e0fb13696470"></a>

## gc_get_target_frame_time

С помощью функции можно получить текущее целевое рамочное значение для автоматического менеджера памяти. Значение возвращено в микросекундах (где 1 000 000 микросекунд равняется одной секунде), а целевое время по умолчанию составляет 100 микросекунд.

[Сигнатура и параметры gc_get_target_frame_time](../API/Garbage_Collection.md#gc_get_target_frame_time)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Garbage_Collection/gc_get_target_frame_time.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Garbage_Collection/gc_get_target_frame_time.htm)

<a id="p-b0e943e62596"></a>

## gc_is_enabled

С помощью функции можно проверить, включен ли автоматический менеджер памяти или нет. Функция будет возвращена true, если она включена или false в ином случае.

[Сигнатура и параметры gc_is_enabled](../API/Garbage_Collection.md#gc_is_enabled)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Garbage_Collection/gc_is_enabled.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Garbage_Collection/gc_is_enabled.htm)

<a id="p-ecfde031b3e4"></a>

## gc_target_frame_time

С помощью функции можно указать автоматическому менеджеру памяти количество времени, которое оно должно быть направлено на прогон каждой кадра. Время указано в микросекундах (где 1 000 000 микросекунд равняется одной секунде), а целевое время кадра по умолчанию 100 микросекунд.

[Сигнатура и параметры gc_target_frame_time](../API/Garbage_Collection.md#gc_target_frame_time)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Garbage_Collection/gc_target_frame_time.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Garbage_Collection/gc_target_frame_time.htm)

<a id="p-9cd04ac234bb"></a>

## weak_ref_alive

С помощью функции можно проверить слабую ссылку на struct, чтобы убедиться, что она все еще "жива" или нет. Вы предлагаете слабую ссылку для проверки (как она возвращена функцией weak_ref_create), и функция будет возвращена true, если struct все еще упоминается где-то или false, если она не собрана и собрана мусор.

[Сигнатура и параметры weak_ref_alive](../API/Garbage_Collection.md#weak_ref_alive)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Garbage_Collection/weak_ref_alive.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Garbage_Collection/weak_ref_alive.htm)

<a id="p-55dfd461d5e5"></a>

## weak_ref_any_alive

С помощью функции можно проверить слабую ссылку на различные структы, чтобы убедиться, что они все еще "живы" или нет. Вы предлагаете множество слабых ссылок для проверки (каждая слабая ссылка должна была быть создана с помощью функции weak_ref_create), и функция будет возвращена true, если какая-либо из структов все еще упоминается где-то или false, если они отсутствуют и были собраны мусор.

[Сигнатура и параметры weak_ref_any_alive](../API/Garbage_Collection.md#weak_ref_any_alive)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Garbage_Collection/weak_ref_any_alive.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Garbage_Collection/weak_ref_any_alive.htm)

<a id="p-d7db5df091ae"></a>

## weak_ref_create

С помощью функции можно создать слабую ссылку на struct или объект, которая затем может быть использована для проверки того, остается ли она «живой» (ссылка) или нет в игре. Вы предлагаете ссылку на struct или объект, который вы хотите отследить, и функция возвратит еще struct, что является слабой ссылкой на этот struct.

[Сигнатура и параметры weak_ref_create](../API/Garbage_Collection.md#weak_ref_create)

Разделы страницы — Usage Notes.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Garbage_Collection/weak_ref_create.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Garbage_Collection/weak_ref_create.htm)
