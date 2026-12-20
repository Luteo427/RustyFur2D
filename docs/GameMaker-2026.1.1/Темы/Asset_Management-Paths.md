# Asset Management / Paths

[Все разделы](../Темы.md)

<a id="p-029d62e39df5"></a>

## Path Manipulation

В GameMaker году вы не ограничиваетсяе только путями, которые вы делаете с помощью The Path Editor. Существует ряд функций, которые могут быть использованы для манипулирования и изменения этих путей в рабочее время, или даже для создания новых, а затем для изменения и манипулирования ими.

Для изменения маршрутов используются следующие функции:

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Paths/Path_Manipulation/Path_Manipulation.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Paths/Path_Manipulation/Path_Manipulation.htm)

<a id="p-f37acdb8d4a6"></a>

## path_add

С помощью функции можно создать путь в GameMaker без использования редактора.

[Сигнатура и параметры path_add](../API/Asset_Management-Paths.md#path_add)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Paths/Path_Manipulation/path_add.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Paths/Path_Manipulation/path_add.htm)

<a id="p-cbac08c19c2a"></a>

## path_add_point

С помощью функции можно добавить точку к заданной дорожке и установить коэффициент скорости. Эта точка добавляется к концу дорожки, независимо от положения точки, и этот коэффициент равен процентной доле в path_speed, которая на самом деле проходит в следующем объекте, когда он достигает этой точки пути.

[Сигнатура и параметры path_add_point](../API/Asset_Management-Paths.md#path_add_point)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Paths/Path_Manipulation/path_add_point.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Paths/Path_Manipulation/path_add_point.htm)

<a id="p-65cb8ffef766"></a>

## path_append

С помощью функции можно прикрепить один путь к другому, эффективно соединив их вместе.

[Сигнатура и параметры path_append](../API/Asset_Management-Paths.md#path_append)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Paths/Path_Manipulation/path_append.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Paths/Path_Manipulation/path_append.htm)

<a id="p-87877dfa043a"></a>

## path_assign

С помощью функции можно копировать данные о пути с одного пути на другой. Путь, который копируется для первой очистки (если у него есть точки пути), будет полностью перезаписан путем копирования.

[Сигнатура и параметры path_assign](../API/Asset_Management-Paths.md#path_assign)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Paths/Path_Manipulation/path_assign.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Paths/Path_Manipulation/path_assign.htm)

<a id="p-8cc2bc7e8bcb"></a>

## path_change_point

С помощью функции можно изменить положение и/или коэффициент скорости любой точки, ранее определенной для пути (путь может быть создана в редакторе пути или через код с использованием path_add(). Если использовать путь от Asset Browser, заметьте, что функция изменит фактический актив, и таким образом навсегда повлияет на то, как этот путь используется всеми объектами в игре с момента использования функции до конца игры.

[Сигнатура и параметры path_change_point](../API/Asset_Management-Paths.md#path_change_point)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Paths/Path_Manipulation/path_change_point.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Paths/Path_Manipulation/path_change_point.htm)

<a id="p-f516347be8a1"></a>

## path_clear_points

С помощью функции можно удалить все определения точек с пути, фактически создавая «пустоту». Это не удаляет путь, потому что вы должны использовать path_delete(), однако следует отметить, что эта функция меняет фактический параметр пути, и поэтому навсегда повлияет на то, как этот путь используется всеми объектами в игре с момента использования функции до конца игры.

[Сигнатура и параметры path_clear_points](../API/Asset_Management-Paths.md#path_clear_points)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Paths/Path_Manipulation/path_clear_points.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Paths/Path_Manipulation/path_clear_points.htm)

<a id="p-8f6930493d93"></a>

## path_delete

Вы можете использовать этот код для удаления траектории из памяти. Если этот путь был создан динамическо с использованием path_add(), переменная, которая содержит индекс пути, более не будет действительна для доступа к дорожке, так как она больше не существует, и если дорожка была создана с помощью редактора "Перспективы", то доступ к дорожке уже не может быть обеспечен во всей игре, поскольку вы постоянно ее удаляете.

[Сигнатура и параметры path_delete](../API/Asset_Management-Paths.md#path_delete)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Paths/Path_Manipulation/path_delete.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Paths/Path_Manipulation/path_delete.htm)

<a id="p-90912531437f"></a>

## path_delete_point

С помощью функции можно удалить точку из указанного пути. Путь точки пронумерованы от 0, так что первая точка всегда является 0й точкой, а последняя точка пути будет path_get_number() - 1.

[Сигнатура и параметры path_delete_point](../API/Asset_Management-Paths.md#path_delete_point)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Paths/Path_Manipulation/path_delete_point.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Paths/Path_Manipulation/path_delete_point.htm)

<a id="p-6b7295ffef79"></a>

## path_duplicate

Эта функция берет путь и копирует его в новый путь. Новый путь создается в процессе, и его индекс возвращается для использования во всех дальнейших звонках для использования этого нового пути.

[Сигнатура и параметры path_duplicate](../API/Asset_Management-Paths.md#path_duplicate)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Paths/Path_Manipulation/path_duplicate.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Paths/Path_Manipulation/path_duplicate.htm)

<a id="p-7ae600d45637"></a>

## path_exists

Эта функция возвращает, существует ли путь с данным индексом или нет.

[Сигнатура и параметры path_exists](../API/Asset_Management-Paths.md#path_exists)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Paths/Path_Manipulation/path_exists.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Paths/Path_Manipulation/path_exists.htm)

<a id="p-49e96e3c64b9"></a>

## path_flip

Эта функция берет все точки пути и переворачивает их по горизонтальной оси, меняя фактический элемент пути.

[Сигнатура и параметры path_flip](../API/Asset_Management-Paths.md#path_flip)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Paths/Path_Manipulation/path_flip.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Paths/Path_Manipulation/path_flip.htm)

<a id="p-6549fb057fc9"></a>

## path_insert_point

С помощью функции можно вставить новую точку в путь (путь может быть создана в редакторе пути или через код с использованием path_add()). Эта точка будет добавлена в путь перед точкой "n", которая указана в функции.

[Сигнатура и параметры path_insert_point](../API/Asset_Management-Paths.md#path_insert_point)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Paths/Path_Manipulation/path_insert_point.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Paths/Path_Manipulation/path_insert_point.htm)

<a id="p-a5ba67005372"></a>

## path_mirror

Эта функция берет все точки пути и отражает их по вертикальной оси, меняя фактический элемент пути.

[Сигнатура и параметры path_mirror](../API/Asset_Management-Paths.md#path_mirror)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Paths/Path_Manipulation/path_mirror.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Paths/Path_Manipulation/path_mirror.htm)

<a id="p-543a19d5a4d7"></a>

## path_rescale

Функция служит для изменения масштабации данного пути вдоль как (или либо) вертикальной, так и горизонтальной оси, в основном перемещая каждую из точек траектории в новое положение, соответствующее этой шкале, вокруг центра пути. Эта функция меняет фактический параметр пути, и поэтому будет постоянно влиять на то, как этот путь используется всеми объектами в игре с момента использования функции до конца игры.

[Сигнатура и параметры path_rescale](../API/Asset_Management-Paths.md#path_rescale)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Paths/Path_Manipulation/path_rescale.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Paths/Path_Manipulation/path_rescale.htm)

<a id="p-141a1a26497e"></a>

## path_reverse

С помощью функции можно изменить порядок, в котором нумерованы отдельные точки пути, так что, например, если путь имеет 5 точек, точка 0 становится пунктом 4, точка 1 не будет изменяться, а точка 2 не изменится. Фактическое положение точек остается неизменным, только порядок обработки данных изменяется.

[Сигнатура и параметры path_reverse](../API/Asset_Management-Paths.md#path_reverse)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Paths/Path_Manipulation/path_reverse.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Paths/Path_Manipulation/path_reverse.htm)

<a id="p-e01a316434f0"></a>

## path_rotate

Вы можете использовать эту функцию, чтобы повернуть определенный путь вокруг его центра. Помните, что в GameMaker году (если вы не используете физику) углы рассчитываются против часовой стрелки, так что поворот пути на 90 градусов поворачивает путь влево.

[Сигнатура и параметры path_rotate](../API/Asset_Management-Paths.md#path_rotate)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Paths/Path_Manipulation/path_rotate.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Paths/Path_Manipulation/path_rotate.htm)

<a id="p-856be921b7c6"></a>

## path_set_closed

Эта функция может использоваться для обозначения данного пути как открытого (ложного) или закрытого (настоящее). По умолчанию для вновь созданного пути закрыто (на самом деле).

[Сигнатура и параметры path_set_closed](../API/Asset_Management-Paths.md#path_set_closed)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Paths/Path_Manipulation/path_set_closed.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Paths/Path_Manipulation/path_set_closed.htm)

<a id="p-5141cb3b4809"></a>

## path_set_kind

Функция служит для установления того пути, каким вы хотите, чтобы указанный ресурс был. Это может быть либо прямой путь (назначить до 0), либо гладкий путь (назначить до 1), и в этом случае необходимо также учитывать точность пути (точность может быть установлена также с использованием path_set_precision()).

[Сигнатура и параметры path_set_kind](../API/Asset_Management-Paths.md#path_set_kind)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Paths/Path_Manipulation/path_set_kind.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Paths/Path_Manipulation/path_set_kind.htm)

<a id="p-13c4e1ea78e2"></a>

## path_set_precision

С помощью функции можно изменить "гибкость" пути. Это значение должно быть между 1 и 8 с низким значением, создавая более прямые края с более острыми кривыми между точками, в то время как большее значение будет округлять точки и делать путь гораздо более "извилистым".

[Сигнатура и параметры path_set_precision](../API/Asset_Management-Paths.md#path_set_precision)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Paths/Path_Manipulation/path_set_precision.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Paths/Path_Manipulation/path_set_precision.htm)

<a id="p-4690b85952ac"></a>

## path_shift

С помощью функции можно переместить путь вдоль горизонтальной и вертикальной оси. Обратите внимание, что это не будет иметь видимого эффекта в игре, если объект вслед за сдвинутым путем следует относительно (а не абсолютно), поскольку положение пути игнорируется тогда.

[Сигнатура и параметры path_shift](../API/Asset_Management-Paths.md#path_shift)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Paths/Path_Manipulation/path_shift.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Paths/Path_Manipulation/path_shift.htm)

<a id="p-1ed02b9e227f"></a>

## Path Variables

Следующие переменные встроены во все случаи создания объекта и могут использоваться для получения информации о пути или изменения определенных свойств:

ПРИМЕЧАНИЕ Вы можете найти дополнительную информацию о переменных объектов в данном случае: случай объектов.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Paths/Path_Variables/Path_Variables.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Paths/Path_Variables/Path_Variables.htm)

<a id="p-d7469ab1cd20"></a>

## path_endaction

Эта встроенная переменная может быть использована для получения или изменения реакции объекта, когда она достигает конца текущего пути. Обычно вы будете устанавливать это при запуске пути с использованием path_start, но вы можете изменить это поведение в зависимости от количества событий в вашей игре.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Paths/Path_Variables/path_endaction.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Paths/Path_Variables/path_endaction.htm)

<a id="p-627a434fb54b"></a>

## path_index

переменная path_index является переменной только для чтения, которая содержит идентификатор для данного параметра пути, который был присвоен объектному случаю с использованием функции path_start. Если объект не имеет выбранного пути, переменная будет установлена на неверный идентификатор (-1).

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Paths/Path_Variables/path_index.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Paths/Path_Variables/path_index.htm)

<a id="p-a3c95d6a39c3"></a>

## path_orientation

Эта встроенная переменная содержит текущую ориентацию траектории, которая была присвоена объекту, когда была названа функция path_start.

Когда путь создан, его ориентация - это по умолчанию 0 градусов, но вы можете установить это значение для всего, что вы хотите использовать.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Paths/Path_Variables/path_orientation.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Paths/Path_Variables/path_orientation.htm)

<a id="p-334ff07e61f6"></a>

## path_position

Эта встроенная переменная может быть использована для получения или установления положения объекта вдоль пути. Значение нормализовано от 0 до 1, так что если вы установите его, например, на 0,5, объект будет перенесен в точно середину пути.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Paths/Path_Variables/path_position.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Paths/Path_Variables/path_position.htm)

<a id="p-94462517400c"></a>

## path_positionprevious

Эта встроенная переменная может быть использована для получения или установления положения объекта вдоль его текущего пути на предыдущем этапе, и является нормализованным значением между 0 и 1, т.е. 0 - исходное положение пути и 1 - конечное положение. Она аналогична x предыдущим и previous переменным в том, как она работает, только она специфична для путей.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Paths/Path_Variables/path_positionprevious.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Paths/Path_Variables/path_positionprevious.htm)

<a id="p-d71833e0bd0c"></a>

## path_scale

Эта встроенная переменная может быть использована для получения или установления шкалы выбранной в настоящее время траектории объекта (как установлено функцией path_start) с значением по умолчанию 1. Это значение скаляра, так что 1 - это шкала 1:1, и при этом она будет установлена до 2, например, удваивается по шкале, а ее значение до 0,5 будет уменьшаться по шкале.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Paths/Path_Variables/path_scale.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Paths/Path_Variables/path_scale.htm)

<a id="p-0bb95734f55f"></a>

## path_speed

Вы можете использовать эту встроенную переменную, чтобы получить или установить скорость пути после начала функции path_start. Вы можете использовать отрицательные значения, чтобы указать, что объект должен следовать по траектории назад.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Paths/Path_Variables/path_speed.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Paths/Path_Variables/path_speed.htm)

<a id="p-2e0ac7527651"></a>

## Paths

GameMaker имеет обширный набор функций и встроенных переменных для использования путей в вашей игре. Этот раздел посвящен основным, которые используются при работе с путями, которые ранее были созданы в The Path Editor, но существуют дополнительные функции, которые позволяют вам создавать собственные пути с помощью кода и манипулировать ими различными способами.

Разделы страницы — Function Reference, Basic, Drawing, Path Manipulation, Variable Reference, Instance Variables.

Примечание Значения возврата path_get_* функций в настоящее время различаются по целевым показателям, которые будут изменены в будущем варианте GameMaker.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Paths/Paths.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Paths/Paths.htm)

<a id="p-c6aac8c09a65"></a>

## path_end

Эта функция заканчивает текущий путь, по которому следует объект, как установлено при названии функции path_start.

[Сигнатура и параметры path_end](../API/Asset_Management-Paths.md#path_end)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Paths/path_end.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Paths/path_end.htm)

<a id="p-65b5cb11c61b"></a>

## path_get_closed

Эта функция может использоваться для возвращения, независимо от того, установлен ли путь закрытым (true) или открытым (false), т.е.

[Сигнатура и параметры path_get_closed](../API/Asset_Management-Paths.md#path_get_closed)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Paths/path_get_closed.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Paths/path_get_closed.htm)

<a id="p-757ba6eeb63e"></a>

## path_get_kind

Эта функция может использоваться для выяснения того, гладкий ли (правда) данный путь (ложный).

[Сигнатура и параметры path_get_kind](../API/Asset_Management-Paths.md#path_get_kind)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Paths/path_get_kind.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Paths/path_get_kind.htm)

<a id="p-be8add626d79"></a>

## path_get_length

Вы можете использовать эту функцию, чтобы получить точную длину пути в пикселях. Это не приблизительная длина от точки до точки, а точная длина вдоль формы пути, даже если путь гладкий с высокой изогнутой точностью.

[Сигнатура и параметры path_get_length](../API/Asset_Management-Paths.md#path_get_length)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Paths/path_get_length.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Paths/path_get_length.htm)

<a id="p-4c671db4850e"></a>

## path_get_name

Эта функция возвращает имя пути, на который сделана ссылка как на строку. Название является тем, что было использовано для определения пути в редакторе или (если путь был создан через функцию кода) она возвращает строку с форматом " _newpathXX" где "XX" - число создаваемого пути, начиная с 0 и приращаяся на единицу каждый раз, когда создается новый путь.

[Сигнатура и параметры path_get_name](../API/Asset_Management-Paths.md#path_get_name)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Paths/path_get_name.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Paths/path_get_name.htm)

<a id="p-b86acd2191c9"></a>

## path_get_number

Эта функция может использоваться для возвращения числа точек на пути.

[Сигнатура и параметры path_get_number](../API/Asset_Management-Paths.md#path_get_number)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Paths/path_get_number.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Paths/path_get_number.htm)

<a id="p-f15b1a45109b"></a>

## path_get_point_speed

С помощью функции можно получить скорость точки (как она определена в редакторе пути или когда вы динамическо добавляете точку пути с использованием path_add_point()), выраженную как процент. Таким образом, если у вас есть точка пути, установленная на 50 в редакторе пути, эта функция возвращает 50 при использовании.

[Сигнатура и параметры path_get_point_speed](../API/Asset_Management-Paths.md#path_get_point_speed)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Paths/path_get_point_speed.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Paths/path_get_point_speed.htm)

<a id="p-0b6b6acf72e3"></a>

## path_get_point_x

Эта функция возвращает x положение (в координатах комнаты) точки, в которую вы введите путь, который вы индексируете. Если точка находится вне диапазона пути (т.е. путь имеет 8 точек и вы запрашиваете x положение точки 10), то значение 0 будет возвращено.

[Сигнатура и параметры path_get_point_x](../API/Asset_Management-Paths.md#path_get_point_x)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Paths/path_get_point_x.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Paths/path_get_point_x.htm)

<a id="p-035ae1c0ab49"></a>

## path_get_point_y

Эта функция возвращает положение y (в координатах комнаты) точки, в которую вы введите путь, который вы индексируете. Если точка находится вне диапазона пути (т.е. путь имеет 8 точек и вы запрашиваете положение y точки 10), то значение 0 будет возвращено.

[Сигнатура и параметры path_get_point_y](../API/Asset_Management-Paths.md#path_get_point_y)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Paths/path_get_point_y.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Paths/path_get_point_y.htm)

<a id="p-eb76956ec462"></a>

## path_get_precision

Эта функция возвращается с той точностью, с какой выбранный путь был "улучшен", и будет иметь целое значение от 1 до 8. Хотя вы можете получить (и установить) это значение для прямого пути, он не будет иметь влияния на то, как объект использует этот путь, поскольку он важен только тогда, когда тип пути установлен для "узкого".

[Сигнатура и параметры path_get_precision](../API/Asset_Management-Paths.md#path_get_precision)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Paths/path_get_precision.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Paths/path_get_precision.htm)

<a id="p-9c6de31253bc"></a>

## path_get_speed

Эта функция возвращает коэффициент скорости любой конкретной позиции на траектории. Это положение должно быть значением между 0 и 1 (вы можете использовать path_position, например, если вам нужно текущее положение объекта), причем 0 - это исходное положение и 1 - конец.

[Сигнатура и параметры path_get_speed](../API/Asset_Management-Paths.md#path_get_speed)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Paths/path_get_speed.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Paths/path_get_speed.htm)

<a id="p-842235c1d71b"></a>

## path_get_x

С помощью функции можно получить координаты x позиции на любом заданном пути. 0 - это начало пути, 1 - конец пути, и все, что находится между ними, равно тому, что идёт по этому пути. Это не обязательно должно быть определяющей точкой пути, оно может быть где угодно.

[Сигнатура и параметры path_get_x](../API/Asset_Management-Paths.md#path_get_x)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Paths/path_get_x.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Paths/path_get_x.htm)

<a id="p-fa852afa284c"></a>

## path_get_y

С помощью функции можно получить координаты y позиции на любом заданном пути. 0 - это начало пути, 1 - конец пути, и все, что в пределах между этим, равно нормализованному расстоянию по длине пути. Это значение не должно быть определяющим пунктом пути, оно может быть где угодно.

[Сигнатура и параметры path_get_y](../API/Asset_Management-Paths.md#path_get_y)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Paths/path_get_y.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Paths/path_get_y.htm)

<a id="p-19f65eabf8a5"></a>

## path_start

Данная функция говорит вызову объекту, чтобы начать выбранный путь. Путь, запущенный объектом, хранится в переменной path_index.

[Сигнатура и параметры path_start](../API/Asset_Management-Paths.md#path_start)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Paths/path_start.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Paths/path_start.htm)
