# Physics

[Все разделы](../Темы.md)

<a id="p-4051a1489475"></a>

## Fixtures

До того как объект в GameMaker году может иметь физические свойства, он должен иметь прикрепляемое к нему приспособление.

Разделы страницы — Creating a Basic Fixture, Properties, Updating Existing Contacts, Function Reference, General, Shapes, Setting Properties, Modifying Bound Fixtures.

Ваш объект физики уже будет иметь базовый крепежный элемент, установленный для него через Object Editor, если он использует физику.

Фиксаторы могут представлять собой коробки, круги, многоугольники или любую другую простую форму, которую вы хотите, поскольку GameMaker обеспечивает функции, которые позволяют вам определять свою собственную форму по точкам, а затем, когда вы имеете форму, вы можете продолжить и определить ее физические свойства.

Создание приспособления требует вызова и хранения значения от physics_fixture_create, установления формы (см. функции формы в списке ниже), добавления точек, присвоения любых факультативных свойств и затем привязки крепления к объекту:

Вы можете определить только крепление в комнате, где установлена физика.

ПРИМЕЧАНИЕ: Вы можете определить одно крепление и привязать его к нескольким точкам объекта (подумайте о бильярдном столе, где все шары имеют одинаковые физические свойства, но каждый из них является незаметным субстанцией). Вы также можете привязать несколько крепежных приспособлений к одному объекту и объединить физические свойства (например, используя два треугольных многоугольника для создания звезды).

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Fixtures/Fixtures.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Fixtures/Fixtures.htm)

<a id="p-d7cffee72cb2"></a>

## physics_fixture_add_point

Эта функция определяет точки многоугольника, которые ранее были установлены на зажимное приспособление с использованием либо physics_fixture_set_polygon_shape, либо они могут использоваться для добавления точек в цепочку крепления к краю с использованием функции physics_fixture_set_chain_shape. Для многоугольной формы эти точки имеют отношение к происхождению крепления, причем центром является (0, 0) положение оси x/y, а последующие координаты рассчитываются как обычно в GameMaker году, причем вниз/правый является +x, +y и вверх/левое существо - x, -y.

[Сигнатура и параметры physics_fixture_add_point](../API/Physics.md#physics_fixture_add_point)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Fixtures/physics_fixture_add_point.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Fixtures/physics_fixture_add_point.htm)

<a id="p-1fb047d2e632"></a>

## physics_fixture_bind

Эта функция связывает данное зажимное приспособление с данным объектом или объектом и возвращает идентификационный номер зажимного приспособления.

[Сигнатура и параметры physics_fixture_bind](../API/Physics.md#physics_fixture_bind)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Fixtures/physics_fixture_bind.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Fixtures/physics_fixture_bind.htm)

<a id="p-e9c1f406bfb9"></a>

## physics_fixture_bind_ext

Эта функция связывает данное зажимное приспособление с данным объектом или объектом при перестановке и возвращает идентификационный номер зажимного приспособления.

[Сигнатура и параметры physics_fixture_bind_ext](../API/Physics.md#physics_fixture_bind_ext)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Fixtures/physics_fixture_bind_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Fixtures/physics_fixture_bind_ext.htm)

<a id="p-be24e69a48ef"></a>

## physics_fixture_create

Эта функция создает новую физику. Возвращающийся индекс должен храниться в переменной, используемой для всех дополнительных функций, которые используются для определения и использования этой арматуры.

[Сигнатура и параметры physics_fixture_create](../API/Physics.md#physics_fixture_create)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Fixtures/physics_fixture_create.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Fixtures/physics_fixture_create.htm)

<a id="p-367a4711a6ea"></a>

## physics_fixture_delete

Эта функция удаляет данное зажимное приспособление, освобождая используемую им память.

[Сигнатура и параметры physics_fixture_delete](../API/Physics.md#physics_fixture_delete)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Fixtures/physics_fixture_delete.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Fixtures/physics_fixture_delete.htm)

<a id="p-0900163ea142"></a>

## physics_fixture_set_angular_damping

Эта функция устанавливает угловое демпфирование данного приспособления.

[Сигнатура и параметры physics_fixture_set_angular_damping](../API/Physics.md#physics_fixture_set_angular_damping)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Fixtures/physics_fixture_set_angular_damping.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Fixtures/physics_fixture_set_angular_damping.htm)

<a id="p-8c3fb34452af"></a>

## physics_fixture_set_awake

Эта функция определяет, должна ли данная физика быть "всыхать" (будь то обработка событий и взаимодействие с окружающими объектами).

[Сигнатура и параметры physics_fixture_set_awake](../API/Physics.md#physics_fixture_set_awake)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Fixtures/physics_fixture_set_awake.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Fixtures/physics_fixture_set_awake.htm)

<a id="p-94371547312e"></a>

## physics_fixture_set_box_shape

Эта функция определяет форму коробки для данного приспособления. Она занимает половину ширины и высоты, поскольку физика использует это значение гораздо больше, чем вся ширина/высота для определения таких вещей, как столкновения.

[Сигнатура и параметры physics_fixture_set_box_shape](../API/Physics.md#physics_fixture_set_box_shape)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Fixtures/physics_fixture_set_box_shape.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Fixtures/physics_fixture_set_box_shape.htm)

<a id="p-32a9528c0ea6"></a>

## physics_fixture_set_chain_shape

Эта функция предписывает данной арматуре использовать "цепную" форму, состоящую из нескольких точек, соединенных с помощью контуров края. Эти точки указаны после вызова этой функции с использованием physics_fixture_add_point.

[Сигнатура и параметры physics_fixture_set_chain_shape](../API/Physics.md#physics_fixture_set_chain_shape)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Fixtures/physics_fixture_set_chain_shape.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Fixtures/physics_fixture_set_chain_shape.htm)

<a id="p-aaae84afbdbc"></a>

## physics_fixture_set_circle_shape

Эта функция определяет форму окружности для вашей арматуры с радиусом, определенным аргументом "рад".

[Сигнатура и параметры physics_fixture_set_circle_shape](../API/Physics.md#physics_fixture_set_circle_shape)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Fixtures/physics_fixture_set_circle_shape.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Fixtures/physics_fixture_set_circle_shape.htm)

<a id="p-0e1d288aeea3"></a>

## physics_fixture_set_collision_group

Эта функция присваивает группу столкновения данной арматуре.

[Сигнатура и параметры physics_fixture_set_collision_group](../API/Physics.md#physics_fixture_set_collision_group)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Fixtures/physics_fixture_set_collision_group.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Fixtures/physics_fixture_set_collision_group.htm)

<a id="p-c448ae67c3e0"></a>

## physics_fixture_set_density

Эта функция определяет плотность данной физики.

[Сигнатура и параметры physics_fixture_set_density](../API/Physics.md#physics_fixture_set_density)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Fixtures/physics_fixture_set_density.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Fixtures/physics_fixture_set_density.htm)

<a id="p-9ecf91bac165"></a>

## physics_fixture_set_edge_shape

Эта функция определяет "линейную" форму для прикрепляемого приспособления.

[Сигнатура и параметры physics_fixture_set_edge_shape](../API/Physics.md#physics_fixture_set_edge_shape)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Fixtures/physics_fixture_set_edge_shape.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Fixtures/physics_fixture_set_edge_shape.htm)

<a id="p-d066e2bd1a0d"></a>

## physics_fixture_set_friction

Эта функция устанавливает трение данной физики.

[Сигнатура и параметры physics_fixture_set_friction](../API/Physics.md#physics_fixture_set_friction)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Fixtures/physics_fixture_set_friction.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Fixtures/physics_fixture_set_friction.htm)

<a id="p-4a572da62446"></a>

## physics_fixture_set_kinematic

Эта функция устанавливает кинематическую фиксацию (коэффициент кинематического элемента не будет затрагиваться какими-либо силами).

[Сигнатура и параметры physics_fixture_set_kinematic](../API/Physics.md#physics_fixture_set_kinematic)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Fixtures/physics_fixture_set_kinematic.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Fixtures/physics_fixture_set_kinematic.htm)

<a id="p-ebabe090f924"></a>

## physics_fixture_set_linear_damping

Эта функция устанавливает линейное демпфирование данного зажимного приспособления.

[Сигнатура и параметры physics_fixture_set_linear_damping](../API/Physics.md#physics_fixture_set_linear_damping)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Fixtures/physics_fixture_set_linear_damping.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Fixtures/physics_fixture_set_linear_damping.htm)

<a id="p-32926ec85994"></a>

## physics_fixture_set_polygon_shape

Данная функция предписывает данному зажимному приспособлению использовать форму многоугольника. Точки должны быть указаны после вызова этой функции с использованием physics_fixture_add_point.

[Сигнатура и параметры physics_fixture_set_polygon_shape](../API/Physics.md#physics_fixture_set_polygon_shape)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Fixtures/physics_fixture_set_polygon_shape.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Fixtures/physics_fixture_set_polygon_shape.htm)

<a id="p-565b0e6d1adf"></a>

## physics_fixture_set_restitution

Эта функция устанавливает реституцию данной физики.

[Сигнатура и параметры physics_fixture_set_restitution](../API/Physics.md#physics_fixture_set_restitution)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Fixtures/physics_fixture_set_restitution.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Fixtures/physics_fixture_set_restitution.htm)

<a id="p-b0aa667bd67f"></a>

## physics_fixture_set_sensor

Эта функция определяет, должно ли данное приспособление быть датчиком.

[Сигнатура и параметры physics_fixture_set_sensor](../API/Physics.md#physics_fixture_set_sensor)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Fixtures/physics_fixture_set_sensor.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Fixtures/physics_fixture_set_sensor.htm)

<a id="p-76a24ab3be57"></a>

## physics_get_density

Эта функция возвращает плотность данного соединенного приспособления.

[Сигнатура и параметры physics_get_density](../API/Physics.md#physics_get_density)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Fixtures/physics_get_density.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Fixtures/physics_get_density.htm)

<a id="p-d41774702dc1"></a>

## physics_get_friction

Эта функция получает значение трения данного соединенного приспособления (а не "базового" крепления).

[Сигнатура и параметры physics_get_friction](../API/Physics.md#physics_get_friction)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Fixtures/physics_get_friction.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Fixtures/physics_get_friction.htm)

<a id="p-95ab7f293a80"></a>

## physics_get_restitution

Эта функция возвращает возврат данной привязки.

[Сигнатура и параметры physics_get_restitution](../API/Physics.md#physics_get_restitution)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Fixtures/physics_get_restitution.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Fixtures/physics_get_restitution.htm)

<a id="p-3e48d8d268e2"></a>

## physics_remove_fixture

Эта функция удаляет (или "некомбинации") связующее приспособление из образца объекта или образцов объекта.

[Сигнатура и параметры physics_remove_fixture](../API/Physics.md#physics_remove_fixture)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Fixtures/physics_remove_fixture.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Fixtures/physics_remove_fixture.htm)

<a id="p-014d43615fbd"></a>

## physics_set_density

Эта функция устанавливает значение плотности данного соединенного приспособления.

[Сигнатура и параметры physics_set_density](../API/Physics.md#physics_set_density)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Fixtures/physics_set_density.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Fixtures/physics_set_density.htm)

<a id="p-2d109a70b93e"></a>

## physics_set_friction

Эта функция устанавливает значение трения данного соединенного приспособления.

[Сигнатура и параметры physics_set_friction](../API/Physics.md#physics_set_friction)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Fixtures/physics_set_friction.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Fixtures/physics_set_friction.htm)

<a id="p-6ff8a976234f"></a>

## physics_set_restitution

Эта функция определяет восстановительную стоимость данного соединенного приспособления.

[Сигнатура и параметры physics_set_restitution](../API/Physics.md#physics_set_restitution)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Fixtures/physics_set_restitution.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Fixtures/physics_set_restitution.htm)

<a id="p-4ef761780e6b"></a>

## Forces

В мире физики GameMaker на объекты влияют не только гравитация и столкновения, но и силы, которые вы предпочитаете применить к ним, и знание правильной силы для применения очень важно, когда вы хотите правильно контролировать объект в рамках физики. Есть две силы, которые могут быть использованы и применены к вашим креплениям:

Существуют следующие функции для применения различных типов сил к встроенным точкам объекта, и каждая функция дает более полное объяснение того, как будет применяться сила, чем наброски, приведенные выше:

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Forces/Forces.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Forces/Forces.htm)

<a id="p-3c9b1de73fef"></a>

## physics_apply_angular_impulse

Эта функция даст угловой импульс для случая объекта с помощью физики. Этот импульс установит угловое вращение по указанному количеству, игнорируя текущий крутящий момент, по существу установит количество "штунка", которое имеется в подставке.

[Сигнатура и параметры physics_apply_angular_impulse](../API/Physics.md#physics_apply_angular_impulse)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Forces/physics_apply_angular_impulse.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Forces/physics_apply_angular_impulse.htm)

<a id="p-417a14661452"></a>

## physics_apply_force

Эта функция применима к текущему случаю объекта с помощью физики.

[Сигнатура и параметры physics_apply_force](../API/Physics.md#physics_apply_force)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Forces/physics_apply_force.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Forces/physics_apply_force.htm)

<a id="p-bb07a1541d2b"></a>

## physics_apply_impulse

Эта функция применима к импульсу в текущем случае объекта с помощью физики.

[Сигнатура и параметры physics_apply_impulse](../API/Physics.md#physics_apply_impulse)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Forces/physics_apply_impulse.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Forces/physics_apply_impulse.htm)

<a id="p-08100ea37da2"></a>

## physics_apply_local_force

Эта функция распространяется на местную силу на текущий экземпляр объекта с помощью физики.

[Сигнатура и параметры physics_apply_local_force](../API/Physics.md#physics_apply_local_force)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Forces/physics_apply_local_force.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Forces/physics_apply_local_force.htm)

<a id="p-d1ea9ac3075b"></a>

## physics_apply_local_impulse

Эта функция применяется к местному импульсу в текущем случае объекта с помощью физики.

[Сигнатура и параметры physics_apply_local_impulse](../API/Physics.md#physics_apply_local_impulse)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Forces/physics_apply_local_impulse.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Forces/physics_apply_local_impulse.htm)

<a id="p-e253d5520c74"></a>

## physics_apply_torque

Эта функция приводит крутящий момент в данном случае объекта с помощью физики.

[Сигнатура и параметры physics_apply_torque](../API/Physics.md#physics_apply_torque)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Forces/physics_apply_torque.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Forces/physics_apply_torque.htm)

<a id="p-411ccc334109"></a>

## Joints

В мире физики GameMaker суставы используются для ограничения объектов в мире или друг для друга. Типичные примеры в играх включают в себя тряпки, тетеры и шкипы, но суставы могут быть объединены различными способами, чтобы создать интересные движения или добавить реализм к вашему миру игр.

На следующих страницах описываются имеющиеся суставы и способы их создания:

После создания сустава часто возникает необходимость в знании его свойств, чтобы изменить их в определенное время игры.

ПРИМЕЧАНИЕ Сустав не нужно удалять, когда вы уничтожаете экземпляр объекта, смонтированный в другой экземпляр объекта, и его не нужно удалять в конце комнаты. За исключением очень специфических случаев (см. сустав передачи), поскольку это автоматически рассматривается на GameMaker.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Joints/Joints.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Joints/Joints.htm)

<a id="p-6cd607489718"></a>

## Physics Joint Constants

Существует большое число констант, включенных в GameMaker GML, которые специфичны для суставов между арматурами в мире физики. Они могут использоваться в сочетании со многими различными совместными функциями для настройки или получения информации от них в режиме реального времени во время работы физики.

Разделы страницы — General, Motors, Revolute Joints, Prismatic Joints, Distance Joints, Weld Joints and Wheel Joints, Friction Joints, Rope Joints.

В целом эти константы будут использоваться в сочетании со следующими функциями:

К любому из имеющихся типов соединений могут применяться следующие константы:

Эти константы относятся к тем суставам, которые имеют прикрепляемый к ним двигатель (револьтный, призматический, колесный):

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Joints/Physics_Joint_Constants.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Joints/Physics_Joint_Constants.htm)

<a id="p-500df75a12dc"></a>

## physics_joint_delete

Эта функция удаляет данный физический сустав.

[Сигнатура и параметры physics_joint_delete](../API/Physics.md#physics_joint_delete)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Joints/physics_joint_delete.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Joints/physics_joint_delete.htm)

<a id="p-1494073a3400"></a>

## physics_joint_distance_create

Эта функция создает дистанционное соединение между двумя камерами физики.

[Сигнатура и параметры physics_joint_distance_create](../API/Physics.md#physics_joint_distance_create)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Joints/physics_joint_distance_create.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Joints/physics_joint_distance_create.htm)

<a id="p-b6a1d23fc336"></a>

## physics_joint_enable_motor

Эта функция определяет, можно ли включить или отключить двигатель на физике с помощью двигателя.

[Сигнатура и параметры physics_joint_enable_motor](../API/Physics.md#physics_joint_enable_motor)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Joints/physics_joint_enable_motor.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Joints/physics_joint_enable_motor.htm)

<a id="p-c5d3aff8a2c1"></a>

## physics_joint_friction_create

Эта функция создает фрикционное сустав между двумя точками физики.

[Сигнатура и параметры physics_joint_friction_create](../API/Physics.md#physics_joint_friction_create)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Joints/physics_joint_friction_create.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Joints/physics_joint_friction_create.htm)

<a id="p-fa1287172330"></a>

## physics_joint_gear_create

Эта функция создает сустав передачи между двумя камерами физики.

[Сигнатура и параметры physics_joint_gear_create](../API/Physics.md#physics_joint_gear_create)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Joints/physics_joint_gear_create.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Joints/physics_joint_gear_create.htm)

<a id="p-01d29865807f"></a>

## physics_joint_get_value

Эта функция возвращает значение совместного имущества, соответствующего данной константе.

[Сигнатура и параметры physics_joint_get_value](../API/Physics.md#physics_joint_get_value)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Joints/physics_joint_get_value.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Joints/physics_joint_get_value.htm)

<a id="p-48a3f5823a45"></a>

## physics_joint_prismatic_create

Эта функция создает призматическое сустав между двумя точками физики.

[Сигнатура и параметры physics_joint_prismatic_create](../API/Physics.md#physics_joint_prismatic_create)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Joints/physics_joint_prismatic_create.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Joints/physics_joint_prismatic_create.htm)

<a id="p-0eb1a23066a7"></a>

## physics_joint_pulley_create

Эта функция создает ручной сустав между двумя камерами физики.

[Сигнатура и параметры physics_joint_pulley_create](../API/Physics.md#physics_joint_pulley_create)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Joints/physics_joint_pulley_create.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Joints/physics_joint_pulley_create.htm)

<a id="p-59a6c6d209ab"></a>

## physics_joint_revolute_create

Эта функция создает революционное соединение между двумя точками физики.

[Сигнатура и параметры physics_joint_revolute_create](../API/Physics.md#physics_joint_revolute_create)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Joints/physics_joint_revolute_create.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Joints/physics_joint_revolute_create.htm)

<a id="p-3174e309e72a"></a>

## physics_joint_rope_create

Эта функция создает канатное сустав между двумя камерами физики.

[Сигнатура и параметры physics_joint_rope_create](../API/Physics.md#physics_joint_rope_create)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Joints/physics_joint_rope_create.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Joints/physics_joint_rope_create.htm)

<a id="p-446ef31111b0"></a>

## physics_joint_set_value

Эта функция определяет значение совместного имущества, соответствующего данной константе сустава данного значения.

[Сигнатура и параметры physics_joint_set_value](../API/Physics.md#physics_joint_set_value)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Joints/physics_joint_set_value.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Joints/physics_joint_set_value.htm)

<a id="p-ec4512b7f1e4"></a>

## physics_joint_weld_create

Эта функция создает сварное соединение между двумя точками объекта физики.

[Сигнатура и параметры physics_joint_weld_create](../API/Physics.md#physics_joint_weld_create)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Joints/physics_joint_weld_create.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Joints/physics_joint_weld_create.htm)

<a id="p-a99f46325359"></a>

## physics_joint_wheel_create

Эта функция создает колесное сустав между двумя камерами физики.

[Сигнатура и параметры physics_joint_wheel_create](../API/Physics.md#physics_joint_wheel_create)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Joints/physics_joint_wheel_create.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Joints/physics_joint_wheel_create.htm)

<a id="p-fb12128a45d1"></a>

## Physics

Объединение специальной библиотеки физики с GameMaker означает, что теперь вы можете контролировать все аспекты физического поведения объектов в мире игры, в частности столкновения и взаимодействие объектов. "традиционная" система столкновения (которую GameMaker по умолчанию) - это "реактивная" система, где вы проверяете на столкновение и затем реагируете на столкновение с кодом, который вы ставите в отдельные объекты.

Физическая система работает совсем иначе, чем обычные столкновения.

Есть кое-что, что вы должны отметить, работая с миром физики GameMaker:

Информацию о физико-функциях можно найти на следующих страницах:

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Physics.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Physics.htm)

<a id="p-0e50db142400"></a>

## Physics Variables

Как и в случае "традиционной" системы столкновений и движения, физика также имеет ряд переменных объектов, отнесенных к каждому объектному случаю объекта при его создании. Некоторые из этих свойств могут быть определены пользователем в GML, но многие из них доступны только для чтения и все больше применимы только в случае столкновения.

Во всех физико-активных объектах существуют следующие переменные, которые могут быть считываны и записаны (т.е. изменены) с использованием кода, полученного от объектов и сценарных функций:

Некоторые переменные являются переменными только для чтения, что означает, что содержащаяся в них информация не может быть изменена с помощью кода объекта или сценария (но она может быть изменена внутри на GameMaker, поэтому они являются переменными, а не константами).

Наконец, существует ряд временных переменных, которые существуют в физико-ориентированных объектах и создаются только в случае столкновения.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Physics_Variables/Physics_Variables.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Physics_Variables/Physics_Variables.htm)

<a id="p-6fba9dfeae33"></a>

## phy_active

Эта переменная контролирует, является ли объект в настоящее время "активным".

Устанавливая его до false, объект не сможет участвовать в мире физики, и поставим его до true снова.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Physics_Variables/phy_active.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Physics_Variables/phy_active.htm)

<a id="p-29a22e41a878"></a>

## phy_angular_damping

Эта переменная может использоваться для определения углового демпинга объекта, или она может быть использована для того, чтобы получить текущее угловое демпфирование. Демпинг представляет собой количество "устойчивости" углового вращения, которое имеет физика, при более низком значении, позволяющем объекту вращаться быстрее после столкновения (например), и более высокое значение, что требует более сильного толкания и более медленного поворота.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Physics_Variables/phy_angular_damping.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Physics_Variables/phy_angular_damping.htm)

<a id="p-658a36b008d5"></a>

## phy_angular_velocity

Эта переменная может использоваться для определения угловой скорости объекта, или она может быть использована для получения текущей угловой скорости в градусах в секунду, и использованное значение может быть либо положительным (для вращения по часовой стрелке), либо отрицательным (для вращения против часовой стрелки). Если вы установите это на объекте, который ранее был статичным (ie: плотность 0), то он станет кинематическим объектом и начнет вращаться.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Physics_Variables/phy_angular_velocity.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Physics_Variables/phy_angular_velocity.htm)

<a id="p-89fa4e99373c"></a>

## phy_bullet

Эта переменная определяет, является ли объект чрезвычайно быстрым движущимся (например, пулей). Значение по умолчанию составляет false, но в случае установки на true это указывает GameMaker, что объект будет перемещаться с такой высокой скоростью, что потребуется более дорогостоящее обнаружение столкновения для обеспечения того, чтобы он не проходил через другие незамеченные экземпляры объекта.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Physics_Variables/phy_bullet.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Physics_Variables/phy_bullet.htm)

<a id="p-11ee82b5a36d"></a>

## phy_col_normal_x

Этот массив считывает х компонента столкновения в норме, соответствующей значению массива phy_collision_x.

Для каждого пункта контакта характерен соответствующий нормальный контакт (который обычно является одинаковым для всех точек соприкосновения в момент столкновения).

Эта переменная доступна только при столкновении объекта с физикой.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Physics_Variables/phy_col_normal_x.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Physics_Variables/phy_col_normal_x.htm)

<a id="p-90cbfc532863"></a>

## phy_col_normal_y

Только эта переменная возвращает y компонент столкновения нормально, что соответствует значению массива phy_collision_y.

Для каждого пункта контакта характерен соответствующий нормальный контакт (который обычно является одинаковым для всех точек соприкосновения в момент столкновения).

Эта переменная доступна только при столкновении объекта с физикой.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Physics_Variables/phy_col_normal_y.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Physics_Variables/phy_col_normal_y.htm)

<a id="p-7a6762717060"></a>

## phy_collision_points

Эта переменная считывает количество точек столкновения, обнаруженных между двумя точками удара.

В результате этой функции было возвращено количество предметов в встроенных массивах phy_collision_x, phy_collision_y, phy_col_normal_x и phy_col_normal_y в ходе нынешнего столкновения.

Эта переменная доступна только при столкновении объекта с физикой.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Physics_Variables/phy_collision_points.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Physics_Variables/phy_collision_points.htm)

<a id="p-32893bc602a5"></a>

## phy_collision_x

Этот массив только считывает координаты х каждой точки, обнаруженной при столкновении между двумя точками объекта с помощью физики.

Эта переменная доступна только при столкновении объекта с физикой.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Physics_Variables/phy_collision_x.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Physics_Variables/phy_collision_x.htm)

<a id="p-0b09c0e4b794"></a>

## phy_collision_y

Эта массивная система возвращает координаты y каждой точки, обнаруженной при столкновении между двумя точками объекта с помощью физики.

Эта переменная доступна только при столкновении объекта с физикой.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Physics_Variables/phy_collision_y.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Physics_Variables/phy_collision_y.htm)

<a id="p-5d85cca4d54a"></a>

## phy_com_x

Эта переменная считывается только с помощью возврата положения x центра массы объекта. Это рассчитывается автоматически на основе плотности, инерции и массы объекта, как определено соответствующими функциями.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Physics_Variables/phy_com_x.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Physics_Variables/phy_com_x.htm)

<a id="p-7e70fe701678"></a>

## phy_com_y

Эта переменная считывается только с помощью возврата положения y центра массы объекта. Это рассчитывается автоматически на основе плотности, инерции и массы образца объекта, определяемых соответствующими функциями.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Physics_Variables/phy_com_y.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Physics_Variables/phy_com_y.htm)

<a id="p-9247a13f6a8c"></a>

## phy_dynamic

Динамический экземпляр объекта - это случай, полностью смоделированный в мире физики, и эта переменная, только считываемая, возвращает true, если проверяемый объект полностью смоделирован или false, если нет.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Physics_Variables/phy_dynamic.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Physics_Variables/phy_dynamic.htm)

<a id="p-62087b66737c"></a>

## phy_fixed_rotation

Эта переменная может использоваться для определения того, может ли объект быть затронут силой вращения (по умолчанию false). Если эта величина установлена до true, то никакая внешняя сила (либо от закодированных импульсов или сил, либо от столкновений) не повлияет на значение вращения объекта, и она должна быть установлена вручную с использованием переменной phy_rotation.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Physics_Variables/phy_fixed_rotation.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Physics_Variables/phy_fixed_rotation.htm)

<a id="p-79e8deb14f15"></a>

## phy_inertia

Инерция - это измерение того, как трудно сделать что-то начало или прекращение движения, так что чем меньше значение для этой переменной, только считываемой, и чем проще будет установить объект в движении, в то время как более высокие значения потребуют больше силы, чтобы начать движение

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Physics_Variables/phy_inertia.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Physics_Variables/phy_inertia.htm)

<a id="p-d5ec2cc32aa1"></a>

## phy_kinematic

Эта переменная будет возвращена true, если объект будет классифицирован как кинематический объект, или false, если это не так. Кинематический объект - это объект, имеющий бесконечное значение массы (плотность 0), но может двигаться.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Physics_Variables/phy_kinematic.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Physics_Variables/phy_kinematic.htm)

<a id="p-39e81e5aca2b"></a>

## phy_linear_damping

Эта переменная может использоваться для установления линейного демпинга объекта, или она может быть использована для получения текущего линейного демпинга. Демпинг - это количество "устойчивости" для движения вперед, которое имеет физика, при более низком значении, позволяющем объекту двигаться и ускорять, и более высокое значение, что требует более сильного толкания.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Physics_Variables/phy_linear_damping.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Physics_Variables/phy_linear_damping.htm)

<a id="p-39fa2e192ba3"></a>

## phy_linear_velocity_x

Эта переменная может быть использована для получения или изменения компонента x в вектора линейной скорости объекта и определена в пикселях в секунду (для пикселей на шаг см. phy_speed_x). Изменение этого в случае статического объекта (ie: экземпляр объекта с плотностью 0) преобразует его в кинематический экземпляр объекта

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Physics_Variables/phy_linear_velocity_x.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Physics_Variables/phy_linear_velocity_x.htm)

<a id="p-63128bb1b842"></a>

## phy_linear_velocity_y

Эта переменная может быть использована для получения или изменения компонента y в вектора линейной скорости объекта и определена в пикселях в секунду (для пикселей на шаг см. phy_speed_y). Изменение этого параметра для статического объекта (ie: экземпляр объекта с плотностью 0) преобразует его в кинематический экземпляр объекта

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Physics_Variables/phy_linear_velocity_y.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Physics_Variables/phy_linear_velocity_y.htm)

<a id="p-bf6cbeccf9ea"></a>

## phy_mass

Эта переменная считывает массу объекта в килограммах. Это значение рассчитывается автоматически на основе площади поверхности установленных приспособлений и значений их плотности, однако его можно изменить с помощью функции physics_mass_properties().

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Physics_Variables/phy_mass.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Physics_Variables/phy_mass.htm)

<a id="p-ed2fb71bb302"></a>

## phy_position_x

Эта переменная может быть использована для получения (или установки) положения x объекта в комнате мира физики игр. Обратите внимание, что мир физики может создавать ошибки, когда объект двигается напрямую, настраивая эту переменную, поскольку она прерывает непрерывное моделирование.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Physics_Variables/phy_position_x.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Physics_Variables/phy_position_x.htm)

<a id="p-f73d9bf6a9a4"></a>

## phy_position_xprevious

Эта переменная может быть использована только для того, чтобы получить предыдущее x положение объекта в комнате мира физики игр. Это положение объекта в мире физики на предыдущем шаге к текущему.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Physics_Variables/phy_position_xprevious.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Physics_Variables/phy_position_xprevious.htm)

<a id="p-622c7f08c46d"></a>

## phy_position_y

Эта переменная может быть использована для получения (или установки) положения y объекта в комнате мира физики игр. Обратите внимание, что мир физики может создавать ошибки, когда объект двигается напрямую настройкой этой переменной, так как он прерывает непрерывное моделирование.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Physics_Variables/phy_position_y.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Physics_Variables/phy_position_y.htm)

<a id="p-4ff2a8738d81"></a>

## phy_position_yprevious

Эта переменная может быть использована только для того, чтобы получить предыдущее y положение объекта в комнате мира физики игр. Это положение объекта в мире физики на предыдущем этапе к текущему.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Physics_Variables/phy_position_yprevious.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Physics_Variables/phy_position_yprevious.htm)

<a id="p-44f9f50315d0"></a>

## phy_rotation

Эта переменная может быть использована для получения (или установки) угла объекта в градусах, по аналогии с настройкой или получением image_angle. Вместе с тем следует отметить, что в физике вращение мира рассчитывается в противоположном направлении по сравнению с обычным GameMaker игровым миром, что означает, что векторные функции, как point_direction(), должны быть изменены их обратные значения (что вполне позитивно и отрицательно должно решить эту проблему).

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Physics_Variables/phy_rotation.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Physics_Variables/phy_rotation.htm)

<a id="p-745e3e32588b"></a>

## phy_sleeping

Эта только считываемая переменная возвращает, является ли объект в настоящее время "спящим" (true), или нет (false), "спящий" объект - это случай, который не активно участвует в каком-либо физическом имитации. GameMaker поставят объекты в сон для сохранения циклов моделирования, когда объект находится в состоянии покоя, а не в столкновении с другим объектом.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Physics_Variables/phy_sleeping.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Physics_Variables/phy_sleeping.htm)

<a id="p-7ff64a0896c4"></a>

## phy_speed

Эта переменная только считывает текущую скорость допускаемой физики, выбранную в пикселях на шаг. Если вам нужно изменить это значение, вы должны изменить векторы x и y с помощью переменных phy_speed_x и phy_speed_y.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Physics_Variables/phy_speed.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Physics_Variables/phy_speed.htm)

<a id="p-c7853598aa37"></a>

## phy_speed_x

Эта переменная может быть использована для получения или изменения компонента x вектора линейной скорости объекта и определена в пикселях на ступень (для пикселей в секунду см. phy_linear_velocity_x). Изменение этого элемента для статического объекта (ie: экземпляр объекта с плотностью 0) преобразует его в кинематический экземпляр объекта.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Physics_Variables/phy_speed_x.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Physics_Variables/phy_speed_x.htm)

<a id="p-24a2caf11bc6"></a>

## phy_speed_y

Эта переменная может быть использована для получения или изменения компонента y в векторах линейной скорости объекта и определена в пикселях на ступень (для пикселей в секунду см. phy_linear_velocity_y). Изменение этого параметра для статического объекта (ie: экземпляр объекта с плотностью 0) превратит его в кинематический экземпляр объекта.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Physics_Variables/phy_speed_y.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Physics_Variables/phy_speed_y.htm)

<a id="p-d295a96a554f"></a>

## Soft Body Particles

В GameMaker году используется библиотека жесткой физики тела Box2D, и как таковая не допускается физика мягкого тела. Однако расширение Жидкого Fun добавляет частицы в физическую систему, что позволяет создавать смоделированные мягкие тела с помощью жесткой физики тела.

Прежде чем вы начнете создавать свои частицы физики, вам нужно установить для них основные физики, как вы бы сделали крепление в обычной физике.

Для установления и получения данных о глобальной системе частиц имеются следующие функции:

Вы также можете выполнять следующие функции для установки флагов на отдельных частицах (или группах частиц), а также для получения информации, например, о положении или цвете, от одной частицы или одной группы:

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/Soft_Body_Particles.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/Soft_Body_Particles.htm)

<a id="p-ab17a52c8977"></a>

## physics_particle_count

Эта функция повторит количество частиц, которые активны в помещении с физикой.

[Сигнатура и параметры physics_particle_count](../API/Physics.md#physics_particle_count)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_count.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_count.htm)

<a id="p-ada0d2725ecd"></a>

## physics_particle_create

С помощью функции можно создать одну частицу в любой части вашей комнаты игры, установив определенные флаги и свойства. "Флаги" - это обратный показатель комбинации следующих констант:

[Сигнатура и параметры physics_particle_create](../API/Physics.md#physics_particle_create)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_create.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_create.htm)

<a id="p-d851bd609edd"></a>

## physics_particle_delete

С помощью функции можно удалить (отключить) частицу из модели физики в данном помещении. Функция использует уникальный идентификатор частицы для удаления, возвращаемый функцией physics_particle_create().

[Сигнатура и параметры physics_particle_delete](../API/Physics.md#physics_particle_delete)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_delete.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_delete.htm)

<a id="p-9c4bc442c2ab"></a>

## physics_particle_delete_region_box

С этой функцией можно удалить (отключить) все частицы, которые входят в пределы определенной прямоугольной области из физики в текущем помещении. Функция принимает положение x и y для центра зоны, чтобы удалить, а также полширины и высоты прямоугольника (в пикселях), который определяет площадь.

[Сигнатура и параметры physics_particle_delete_region_box](../API/Physics.md#physics_particle_delete_region_box)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_delete_region_box.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_delete_region_box.htm)

<a id="p-8cd23f8087fa"></a>

## physics_particle_delete_region_circle

С помощью функции можно удалить (отключить) все частицы, которые входят в пределы определенной зоны окружности из физики моделирования в текущем помещении. Функция принимает положение x и y для центра зоны, чтобы удалить, а также радиус (в пикселях), который определяет зону окружности.

[Сигнатура и параметры physics_particle_delete_region_circle](../API/Physics.md#physics_particle_delete_region_circle)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_delete_region_circle.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_delete_region_circle.htm)

<a id="p-fad080ed9255"></a>

## physics_particle_delete_region_poly

С помощью функции можно удалить (отменить) все частицы, которые входят в пределы определенной многоугольной области из физики моделирования в текущем зале. Функция принимает (ранее созданное) ds_list(), содержащую x/y положение каждой точки многоугольника, с четными позициями в списке являются координаты x и нечетные позиции координат y, т.е. для треугольника ваш список будет иметь шесть позиций, а позиция 0, 2 и 4 - координаты х и 1, 3 и 5 координаты y.

[Сигнатура и параметры physics_particle_delete_region_poly](../API/Physics.md#physics_particle_delete_region_poly)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_delete_region_poly.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_delete_region_poly.htm)

<a id="p-093ed2366416"></a>

## physics_particle_draw

Эта функция нарисует спринтное изображение в положении всех частиц, которые имеют одинаковое значение категории пользователя и которые имеют флаги, которые совпадают с теми, которые установлены для маски. Значение маски определяется таким же образом, как вы определяете флаги при создании частицы (см. функцию physics_particle_create(), например), т.е. с помощью битуминозной функции или &amp;quot; ___ &amp;quot; для маскировки соответствующих бит для каждого флага.

[Сигнатура и параметры physics_particle_draw](../API/Physics.md#physics_particle_draw)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_draw.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_draw.htm)

<a id="p-491554365f4f"></a>

## physics_particle_draw_ext

Эта функция нарисует спринтное изображение в положении всех частиц, которые имеют одинаковое значение категории пользователя и которые имеют флаги, которые совпадают с теми, которые установлены для маски. Значение маски определяется таким же образом, как вы определяете флаги при создании частиц (см. функции physics_particle_create(), например), т.е. используя биту или &amp;quot; ___ &amp;quot; для маскировки соответствующих бит для каждого флага.

[Сигнатура и параметры physics_particle_draw_ext](../API/Physics.md#physics_particle_draw_ext)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_draw_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_draw_ext.htm)

<a id="p-dea72342bb63"></a>

## physics_particle_get_damping

С помощью функции можно выяснить, что представляет собой текущее линейное демпинг для частиц в физико-моделировании (вы можете установить это значение с помощью physics_particle_set_damping()).

[Сигнатура и параметры physics_particle_get_damping](../API/Physics.md#physics_particle_get_damping)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_get_damping.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_get_damping.htm)

<a id="p-d59068345dc0"></a>

## physics_particle_get_data

Эта функция возвращает различные элементы информации о каждой частице в физике с помощью проверяемых флагов.

[Сигнатура и параметры physics_particle_get_data](../API/Physics.md#physics_particle_get_data)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_get_data.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_get_data.htm)

<a id="p-a971e890dda6"></a>

## physics_particle_get_data_particle

Эта функция возвращает различные элементы информации об одной частице в физике с помощью проверяемых флагов.

[Сигнатура и параметры physics_particle_get_data_particle](../API/Physics.md#physics_particle_get_data_particle)

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| phy_particle_data_flag_typeflags | — | Флаг, который стоит за частицей. |
| phy_particle_data_flag_position | — | Положение частицы в x и y. |
| phy_particle_data_flag_velocity | — | Горизонтальная и вертикальная скорость. |
| phy_particle_data_flag_colour | — | Цвет и альфа-значение (гексадековое). |
| phy_particle_data_flag_category | — | Категория частиц (определенная при создании частиц). |
| ind | Physics Particle ID | Индекс (ID) частицы для получения данных. |
| buffer | Buffer | (ранее созданный) буфер для хранения данных. |
| flags | Physics Particle Data Flag Constant(s) | Флаги, используемые для извлечения данных о конкретных типах частиц. |

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_get_data_particle.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_get_data_particle.htm)

<a id="p-e6fe6ecd33cd"></a>

## physics_particle_get_density

С помощью функции можно выяснить, какая плотность течений для частиц в физике имитации (вы можете установить это значение с помощью physics_particle_set_density()).

[Сигнатура и параметры physics_particle_get_density](../API/Physics.md#physics_particle_get_density)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_get_density.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_get_density.htm)

<a id="p-368f367e5f88"></a>

## physics_particle_get_gravity_scale

С помощью функции можно выяснить, какой коэффициент гравитации представляет собой для частиц в физике (вы можете установить это значение с помощью physics_particle_set_gravity_scale()).

[Сигнатура и параметры physics_particle_get_gravity_scale](../API/Physics.md#physics_particle_get_gravity_scale)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_get_gravity_scale.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_get_gravity_scale.htm)

<a id="p-30025497a749"></a>

## physics_particle_get_group_flags

С помощью функции можно получить флаги группы для группы частиц. Групповое значение - это то, что было возвращено, когда вы создали группу частиц с помощью функции physics_particle_group_end(), и функция возвращает значение, которое является совокупным значением текущего флага.

[Сигнатура и параметры physics_particle_get_group_flags](../API/Physics.md#physics_particle_get_group_flags)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_get_group_flags.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_get_group_flags.htm)

<a id="p-60286c5473cf"></a>

## physics_particle_get_max_count

С помощью функции можно выяснить, что представляет собой текущее значение цоколя на частицах, разрешенных в физико-моделировании (вы можете установить это значение с помощью physics_particle_set_max_count()).

[Сигнатура и параметры physics_particle_get_max_count](../API/Physics.md#physics_particle_get_max_count)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_get_max_count.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_get_max_count.htm)

<a id="p-513ffef26532"></a>

## physics_particle_get_radius

С помощью функции можно выяснить, какой радиус (в пикселях) находится для частиц в физике (вы можете установить это значение с помощью physics_particle_set_radius()).

[Сигнатура и параметры physics_particle_get_radius](../API/Physics.md#physics_particle_get_radius)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_get_radius.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_get_radius.htm)

<a id="p-9bd1c260224f"></a>

## physics_particle_group_add_point

Эта функция устанавливает точку в комнате для определения формы многоугольника, который будет использоваться для создания группы мягких частиц тела. Вы должны были предварительно сигнализировать GameMaker, что вы собираетесь определить форму многоугольника с помощью функции physics_particle_group_polygon(), а затем использовать эту функцию для определения отдельных точек многоугольника.

[Сигнатура и параметры physics_particle_group_add_point](../API/Physics.md#physics_particle_group_add_point)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_group_add_point.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_group_add_point.htm)

<a id="p-40edcd95f835"></a>

## physics_particle_group_begin

С помощью функции можно создать группу частиц в комнате. Группа частиц - это группа, где частицы, необходимые для создания конкретной формы, образуются одновременно как группа, что позволяет создавать смоделированные мягкие тела с различными свойствами, установленными флагами.

[Сигнатура и параметры physics_particle_group_begin](../API/Physics.md#physics_particle_group_begin)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_group_begin.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_group_begin.htm)

<a id="p-3f4d32afe136"></a>

## physics_particle_group_box

Эта функция определяет форму создаваемой группы частиц. Сначала вы должны начать определение группы с использованием функции physics_particle_group_begin(), а затем использовать эту функцию, чтобы установить приблизительно половину ширины и половину высоты группы в пикселях - приблизительно потому, что точная ширина и высота будут зависеть от размера базовых частиц, как это определено функцией physics_particle_set_radius(), поскольку физико-моделирование пытается "подстроить" как можно больше частиц в определенную форму.

[Сигнатура и параметры physics_particle_group_box](../API/Physics.md#physics_particle_group_box)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_group_box.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_group_box.htm)

<a id="p-146dad73861a"></a>

## physics_particle_group_circle

Эта функция определяет форму группы частиц, которая создается. Сначала вы должны начать определение группы с использованием функции physics_particle_group_begin(), а затем использовать эту функцию для установления приблизительного радиуса группы в пикселях - приблизительно потому, что точный радиус будет зависеть от размера базовых частиц, как определено функцией physics_particle_set_radius(), поскольку физико-моделирование пытается "подстроить" как можно больше частиц в определенную форму.

[Сигнатура и параметры physics_particle_group_circle](../API/Physics.md#physics_particle_group_circle)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_group_circle.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_group_circle.htm)

<a id="p-0da236d4e894"></a>

## physics_particle_group_count

Эта функция возвращает количество частиц, которые активны в одной группе. Индекс группы (ID) - это значение, которое возвращается, когда вы называете функцию physics_particle_group_end().

[Сигнатура и параметры physics_particle_group_count](../API/Physics.md#physics_particle_group_count)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_group_count.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_group_count.htm)

<a id="p-a491efc1f676"></a>

## physics_particle_group_delete

С помощью функции можно удалить (отменить) группу частиц из физики-моделирования в текущей комнате. Функция использует уникальный идентификатор группы для удаления, как это было возвращено функцией physics_particle_group_end().

[Сигнатура и параметры physics_particle_group_delete](../API/Physics.md#physics_particle_group_delete)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_group_delete.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_group_delete.htm)

<a id="p-66bef840ca01"></a>

## physics_particle_group_end

Эта функция используется для завершения определения формы группы частиц.

[Сигнатура и параметры physics_particle_group_end](../API/Physics.md#physics_particle_group_end)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_group_end.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_group_end.htm)

<a id="p-b949b680200b"></a>

## physics_particle_group_get_ang_vel

С помощью функции можно получить угловую скорость группы частиц. Групповое значение - это то, что было возвращено, когда вы создали группу частиц с помощью функции physics_particle_group_end(), и функция возвращает значение, которое является совокупным значением нынешнего флага.

[Сигнатура и параметры physics_particle_group_get_ang_vel](../API/Physics.md#physics_particle_group_get_ang_vel)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_group_get_ang_vel.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_group_get_ang_vel.htm)

<a id="p-f2b786badeab"></a>

## physics_particle_group_get_angle

С помощью функции можно получить вращение (угл) в комнате группы частиц. Групповое значение - это то, что было возвращено, когда вы создали группу частиц с помощью функции physics_particle_group_end(), и функция возвращает значение, которое является совокупным значением установленных флагов.

[Сигнатура и параметры physics_particle_group_get_angle](../API/Physics.md#physics_particle_group_get_angle)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_group_get_angle.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_group_get_angle.htm)

<a id="p-8b145f0341dd"></a>

## physics_particle_group_get_centre_x

С помощью функции можно извлечь x компонент центра массы целой группы частиц. Групповое значение - это то, что было возвращено, когда вы создали группу частиц с помощью функции physics_particle_group_end(), и функция возвращает значение, которое является совокупным значением установленных в настоящее время флагов.

[Сигнатура и параметры physics_particle_group_get_centre_x](../API/Physics.md#physics_particle_group_get_centre_x)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_group_get_centre_x.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_group_get_centre_x.htm)

<a id="p-f7fc60de9b9f"></a>

## physics_particle_group_get_centre_y

С помощью функции можно получить y компонент центра массы целой группы частиц. Групповое значение - это то, что было возвращено, когда вы создали группу частиц с помощью функции physics_particle_group_end(), и функция возвращает значение, которое является совокупным значением нынешнего флага.

[Сигнатура и параметры physics_particle_group_get_centre_y](../API/Physics.md#physics_particle_group_get_centre_y)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_group_get_centre_y.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_group_get_centre_y.htm)

<a id="p-576c7b218be6"></a>

## physics_particle_group_get_data

Эта функция возвращает различные части информации о группе частиц в физике с помощью указанных флагов. Индекс группы (его идентификатор) - это то, что было возвращено функцией physics_particle_group_end, и используемый буфер должен был быть создан ранее с использованием функции buffer_create.

[Сигнатура и параметры physics_particle_group_get_data](../API/Physics.md#physics_particle_group_get_data)

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| phy_particle_data_flag_typeflags | — | Флаг, который стоит за частицей. |
| phy_particle_data_flag_position | — | Положение частицы в x и y. |
| phy_particle_data_flag_velocity | — | Горизонтальная и вертикальная скорость. |
| phy_particle_data_flag_colour | — | Цвет и альфа-значение (гексадековое). |
| phy_particle_data_flag_category | — | Категория частиц (определенная при создании группы, к которой она принадлежит). |
| group | Physics Particle Group ID | Для получения данных по групповому индексу (ID) группы частиц. |
| buffer | Buffer | (ранее созданный) буфер для хранения данных. |
| flags | Physics Particle Data Flag Constant(s) | Флаги, используемые для извлечения данных о конкретных типах частиц. |

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_group_get_data.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_group_get_data.htm)

<a id="p-91da03cb0373"></a>

## physics_particle_group_get_inertia

С помощью функции можно получить инерцию целой группы частиц. Групповое значение - это то, что было возвращено, когда вы создали группу частиц с помощью функции physics_particle_group_end(), и функция возвращает значение, которое является совокупным значением установленных в настоящее время флагов.

[Сигнатура и параметры physics_particle_group_get_inertia](../API/Physics.md#physics_particle_group_get_inertia)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_group_get_inertia.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_group_get_inertia.htm)

<a id="p-d23c440e36af"></a>

## physics_particle_group_get_mass

С помощью функции можно получить массу целой группы частиц. Групповое значение - это то, что было возвращено, когда вы создали группу частиц с помощью функции physics_particle_group_end().

[Сигнатура и параметры physics_particle_group_get_mass](../API/Physics.md#physics_particle_group_get_mass)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_group_get_mass.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_group_get_mass.htm)

<a id="p-90b522cb0ba6"></a>

## physics_particle_group_get_vel_x

С помощью функции можно получить горизонтальную скорость группы частиц. Групповое значение - это то, что было возвращено, когда вы создали группу частиц с помощью функции physics_particle_group_end(), и функция возвращает значение, которое является совокупным значением нынешнего флага.

[Сигнатура и параметры physics_particle_group_get_vel_x](../API/Physics.md#physics_particle_group_get_vel_x)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_group_get_vel_x.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_group_get_vel_x.htm)

<a id="p-16621acecccd"></a>

## physics_particle_group_get_vel_y

С помощью функции можно получить вертикальную скорость группы частиц. Групповое значение - это то, что было возвращено, когда вы создали группу частиц с помощью функции physics_particle_group_end(), и функция возвращает значение, которое является совокупным значением нынешнего флага.

[Сигнатура и параметры physics_particle_group_get_vel_y](../API/Physics.md#physics_particle_group_get_vel_y)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_group_get_vel_y.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_group_get_vel_y.htm)

<a id="p-e2ee04bfada0"></a>

## physics_particle_group_get_x

С помощью функции можно получить положение х в комнате группы частиц. Групповое значение - это то, что было возвращено, когда вы создали группу частиц с помощью функции physics_particle_group_end(), и функция возвращает значение, которое является совокупным значением установленных флагов.

[Сигнатура и параметры physics_particle_group_get_x](../API/Physics.md#physics_particle_group_get_x)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_group_get_x.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_group_get_x.htm)

<a id="p-1100c912bf8c"></a>

## physics_particle_group_get_y

С помощью функции можно получить положение y в комнате группы частиц. Групповое значение - это то, что было возвращено, когда вы создали группу частиц с помощью функции physics_particle_group_end(), и функция возвращает значение, которое является совокупным значением установленных флагов.

[Сигнатура и параметры physics_particle_group_get_y](../API/Physics.md#physics_particle_group_get_y)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_group_get_y.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_group_get_y.htm)

<a id="p-c8c5e6e252b1"></a>

## physics_particle_group_join

С помощью функции можно объединить две группы частиц вместе, и объединённые группы будут вести себя так, как будто они оба являются частью одного существа. Группы должны были быть созданы с перекрывающимися краями, как если бы они еще не прикасались к ним, они не были бы объединены.

[Сигнатура и параметры physics_particle_group_join](../API/Physics.md#physics_particle_group_join)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_group_join.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_group_join.htm)

<a id="p-1691f8f7050c"></a>

## physics_particle_group_polygon

Эта функция определяет форму группы частиц, которая создается. Сначала вы должны начать определение группы с использованием функции physics_particle_group_begin(), и затем вы используете эту функцию, чтобы сказать GameMaker, что вы собираетесь добавить в примерные точки, которые будут использованы для определения формы многоугольника - приблизительно потому, что точная форма будет зависеть от размера базовых частиц, как определено функцией physics_particle_set_radius(), поскольку физика пытается "подстроить" как можно больше частиц в определенную форму.

[Сигнатура и параметры physics_particle_group_polygon](../API/Physics.md#physics_particle_group_polygon)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_group_polygon.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_group_polygon.htm)

<a id="p-f4e0e47b6a15"></a>

## physics_particle_set_category_flags

С помощью функции можно изменить флаги частиц для категории частиц. Значение категории является значением, которое вы определили в функции physics_particle_create() или (если вы создали группу) physics_particle_group_begin(), в то время как флаги являются обратным значением комбинации следующих констант:

[Сигнатура и параметры physics_particle_set_category_flags](../API/Physics.md#physics_particle_set_category_flags)

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| phy_particle_flag_water | — | По умолчанию свойства частицы мягкого тела. |
| phy_particle_flag_zombie | — | Зомби-частица - это частица, которая будет уничтожена в один шаг, когда все остальные будут помечены таким образом. |
| phy_particle_flag_wall | — | Это определяет частицу как статичную, по существу создавая ее как недвижимый объект в физике имитации, поскольку они останутся в фиксированном положении, независимо от того, что с ними столкнётся. |
| phy_particle_flag_spring | — | Весенние частицы порождают эффект присоединения друг к другу, как будто к весне. |
| phy_particle_flag_elastic | — | Электрические частицы деформируются и могут также скачься, когда они вступают в столкновение с другими жесткими телами в физике. |
| phy_particle_flag_viscous | — | Вязкая частица — это частица, которая проявляет «кленчивость» или «сладость», как масло. |
| phy_particle_flag_powder | — | Частицы порошка создают эффект рассеивания, который вы можете увидеть с помощью песка или пыли. |
| phy_particle_flag_tensile | — | Для получения воздействия поверхностного натяжения или изгиба на поверхности жидкого тела используются частицы натяжения. |
| phy_particle_flag_colourmixing | — | Частицы, смешивающие цвет, получают часть цвета других частиц, с которыми они сталкиваются. |
| category | Real | Категория частиц, которую нужно установить. |
| flags | Physics Particle Flag Constant(s) | Флаги, которые должны быть установлены на категории частиц. |

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_set_category_flags.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_set_category_flags.htm)

<a id="p-a5124bf7501d"></a>

## physics_particle_set_damping

С помощью функции можно установить линейное демпинг частиц в симуляции. Дампинг используется для снижения скорости физики симуляционной модели объектов с течением времени, как и сопротивление воздуха в реальном мире.

[Сигнатура и параметры physics_particle_set_damping](../API/Physics.md#physics_particle_set_damping)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_set_damping.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_set_damping.htm)

<a id="p-948a6f8a3b41"></a>

## physics_particle_set_density

С помощью функции можно установить плотность частиц в физике. Устанавливая плотность частиц, вы будете оказывать прямое влияние на то, насколько инерцией она обладает, а также как она реагирует на столкновения, поэтому если вы делаете небольшую частицу с высокой плотностью, то она будет иметь очень большую массу, но если вы определите большую частицу с низкой плотностью, то она будет иметь гораздо меньшую массу.

[Сигнатура и параметры physics_particle_set_density](../API/Physics.md#physics_particle_set_density)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_set_density.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_set_density.htm)

<a id="p-30b93040442b"></a>

## physics_particle_set_flags

С помощью функции можно изменить флаги частиц для отдельной частицы. Индексное значение является идентификатором частиц, возвращаемым функцией physics_particle_create(), в то время как флаги являются обратным значением комбинации следующих констант:

[Сигнатура и параметры physics_particle_set_flags](../API/Physics.md#physics_particle_set_flags)

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| phy_particle_flag_water | — | По умолчанию свойства частицы мягкого тела. |
| phy_particle_flag_zombie | — | Зомби-частица - это частица, которая будет уничтожена в один шаг, когда все остальные будут помечены таким образом. |
| phy_particle_flag_wall | — | Это определяет частицу как статичную, по существу создавая ее как недвижимый объект в физике имитации, поскольку они останутся в фиксированном положении, независимо от того, что с ними столкнётся. |
| phy_particle_flag_spring | — | Весенние частицы порождают эффект присоединения друг к другу, как будто к весне. |
| phy_particle_flag_elastic | — | Электрические частицы деформируются и могут также скачься, когда они вступают в столкновение с другими жесткими телами в физике. |
| phy_particle_flag_viscous | — | Вязкая частица — это частица, которая проявляет «кленчивость» или «сладость», как масло. |
| phy_particle_flag_powder | — | Частицы порошка создают эффект рассеивания, который вы можете увидеть с помощью песка или пыли. |
| phy_particle_flag_tensile | — | Для получения воздействия поверхностного натяжения или изгиба на поверхности жидкого тела используются частицы натяжения. |
| phy_particle_flag_colourmixing | — | Частицы, смешивающие цвет, получают часть цвета других частиц, с которыми они сталкиваются. |
| index | Physics Particle ID | Индекс частицы. |
| flags | Physics Particle Flag Constant(s) | Флаги, которые должны быть на частице. |

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_set_flags.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_set_flags.htm)

<a id="p-c05f430b87c3"></a>

## physics_particle_set_gravity_scale

С этой функцией можно установить коэффициент гравитации частиц в моделировании физики. Эта функция предназначена для предотвращения нестабильности в моделировании физики, особенно при использовании очень небольших частиц, которые могут вести себя непредсказуемо (т.е. при сохранении импульса) в таких сценариях, как взрывы.

[Сигнатура и параметры physics_particle_set_gravity_scale](../API/Physics.md#physics_particle_set_gravity_scale)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_set_gravity_scale.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_set_gravity_scale.htm)

<a id="p-b6a62172f360"></a>

## physics_particle_set_group_flags

С помощью функции можно изменить флаги группы для группы частиц. Групповое значение - это то, что было возвращено, когда вы создали группу частиц с помощью функции physics_particle_group_end(), в то время как флаги являются обратным значением комбинации следующих констант:

[Сигнатура и параметры physics_particle_set_group_flags](../API/Physics.md#physics_particle_set_group_flags)

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| phy_particle_group_flag_solid | — | Группа твердых частиц не позволяет другим приспособлениям разместиться внутри нее. |
| phy_particle_group_flag_rigid | — | Жесткие группы частиц - это те, форма которых не меняется, даже когда они сталкиваются с другими приспособлениями. |
| group | Physics Particle Group ID | Группа частиц настраивается. |
| flags | Physics Particle Group Flag Constant(s) | Флаги, которые будут установлены на группе частиц. |

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_set_group_flags.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_set_group_flags.htm)

<a id="p-765137768d99"></a>

## physics_particle_set_max_count

Эта функция установит общее допустимое количество частиц в физике. Если вы установите это значение до 0, то не будет цоколя, и установка его на любое другое значение остановит любые дальнейшие частицы, которые будут созданы, когда общее число частиц будет равно значению.

[Сигнатура и параметры physics_particle_set_max_count](../API/Physics.md#physics_particle_set_max_count)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_set_max_count.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_set_max_count.htm)

<a id="p-a035e51b5f1e"></a>

## physics_particle_set_radius

С помощью функции можно установить радиус (в пикселях) частиц в физике. Эта функция является глобальной по сфере охвата, так как она изменит радиус не только для новых частиц, созданных после изменения, но и для тех, кто уже присутствует в моделировании.

[Сигнатура и параметры physics_particle_set_radius](../API/Physics.md#physics_particle_set_radius)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_set_radius.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_set_radius.htm)

<a id="p-45e43c6f493b"></a>

## The Physics World

Прежде чем какие-либо физические реакции могут произойти в GameMaker году, вы должны сначала определить мир физики, в котором они произойдут. Если вы не сделаете этого, GameMaker будет по умолчанию на основные функции столкновения, и все другие связанные с физикой коды или настройки будут проигнорированы.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/The_Physics_World/The_Physics_World.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/The_Physics_World/The_Physics_World.htm)

<a id="p-4e8c563a1e9e"></a>

## physics_draw_debug

Эта функция отладывает визуальное представление текущего объекта с помощью физики.

[Сигнатура и параметры physics_draw_debug](../API/Physics.md#physics_draw_debug)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/The_Physics_World/physics_draw_debug.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/The_Physics_World/physics_draw_debug.htm)

<a id="p-9e61bc85aab8"></a>

## physics_pause_enable

Эта функция определяет, следует ли делать паузу на моделиру физики или нет.

[Сигнатура и параметры physics_pause_enable](../API/Physics.md#physics_pause_enable)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/The_Physics_World/physics_pause_enable.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/The_Physics_World/physics_pause_enable.htm)

<a id="p-261edd7ef840"></a>

## physics_world_create

Эта функция будет ассоциировать физику «мир» с комнатой, и все объекты, созданные в комнате, будут вести себя с использованием физики, которая была определена для них и для самого мира.

[Сигнатура и параметры physics_world_create](../API/Physics.md#physics_world_create)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/The_Physics_World/physics_world_create.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/The_Physics_World/physics_world_create.htm)

<a id="p-3e6dac15477d"></a>

## physics_world_draw_debug

Эта функция нарисует представление мировой физики зала.

[Сигнатура и параметры physics_world_draw_debug](../API/Physics.md#physics_world_draw_debug)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/The_Physics_World/physics_world_draw_debug.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/The_Physics_World/physics_world_draw_debug.htm)

<a id="p-d71e9e6325ed"></a>

## physics_world_gravity

Эта функция определяет гравитация для современного мира физики.

[Сигнатура и параметры physics_world_gravity](../API/Physics.md#physics_world_gravity)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/The_Physics_World/physics_world_gravity.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/The_Physics_World/physics_world_gravity.htm)

<a id="p-5ac55603a8ba"></a>

## physics_world_update_iterations

Эта функция определяет количество итераций на шаг, который будет выполнять система физики.

[Сигнатура и параметры physics_world_update_iterations](../API/Physics.md#physics_world_update_iterations)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/The_Physics_World/physics_world_update_iterations.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/The_Physics_World/physics_world_update_iterations.htm)

<a id="p-a3e2fd500789"></a>

## physics_world_update_speed

Эта функция устанавливает количество раз в секунду, которое обновляет физика.

[Сигнатура и параметры physics_world_update_speed](../API/Physics.md#physics_world_update_speed)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/The_Physics_World/physics_world_update_speed.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/The_Physics_World/physics_world_update_speed.htm)

<a id="p-00d779cecbd9"></a>

## physics_debug

Эта функция определяет, выводить ли физики ошибки в окно Выхода.

[Сигнатура и параметры physics_debug](../API/Physics.md#physics_debug)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/physics_debug.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/physics_debug.htm)

<a id="p-2308d278dc90"></a>

## physics_mass_properties

Эта функция может использоваться для установления значений удельной массы и инерции вращения для случая, допускаемого физикой объекта. Обычно масса, центр массы и инерция вращения для случая объекта рассчитываются с использованием комбинации площади поверхности соединенного фиксирующего приспособления и их плотности.

[Сигнатура и параметры physics_mass_properties](../API/Physics.md#physics_mass_properties)

Разделы страницы — Mass, Centre of Mass, Rotational Inertia.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/physics_mass_properties.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/physics_mass_properties.htm)

<a id="p-3fe9cea3e2c3"></a>

## physics_raycast

Эта функция ставит луч против (части) мира физики и возвращает множество строк с информацией о том, где луч ударяет и что обычно происходит в точке удара.

[Сигнатура и параметры physics_raycast](../API/Physics.md#physics_raycast)

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| instance | Object Instance | Объектный пример, который был побит. |
| hitpointX | Real | Х координаты точки удара. |
| hitpointY | Real | Координаты y точки. |
| normalX | Real | x компонент нормального состояния в точке удара. |
| normalY | Real | У-компонент обычного в точке падения. |
| fraction | Real | Часть участка линии, где произошло столкновение, значение 0-1. 0 находится в начальной точке, 1 - в конечной точке, 0,5 - в средней точке и т.д. |
| x_start | Real | Х координаты начальной точки луча. |
| y_start | Real | Координаты y начальной точки луча. |
| x_end | Real | Х координаты конечной точки луча. |
| y_end | Real | Координаты y конечной точки луча. |
| ids | Object Asset or Object Instance or Array | Единственный объект, объект, пример или массив, содержащий комбинацию для проверки луча. |
| all_hits | Boolean | Возвращать ли все хиты или только ближайшие. |
| max_fraction | Real | Максимальная доля луча, чтобы проверить. |

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/physics_raycast.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/physics_raycast.htm)

<a id="p-ab5789cfe9fe"></a>

## physics_test_overlap

Эта функция может использоваться для проверки того, пересекается ли физический корпус вызовного объекта (т.е. любой из его привязок) или будет перекрываться при поворачивании и размещении в данном положении в зале.

[Сигнатура и параметры physics_test_overlap](../API/Physics.md#physics_test_overlap)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/physics_test_overlap.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/physics_test_overlap.htm)
