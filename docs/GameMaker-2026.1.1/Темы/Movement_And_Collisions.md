# Movement And Collisions

[Все разделы](../Темы.md)

<a id="p-34ea29265662"></a>

## Collision Compatibility Mode

В "General Game Options" для вашего проекта вы можете использовать "Collision Competivity Mode" для перехода на унаследованную систему столкновения. Вам нужно будет сделать это, только если вы заметите странное поведение при столкновениях в вашем(ых) существующем(ых) проекте(ах) после модернизации до GameMaker 2022.1 или более новой версии, что изменило порядок столкновений.

Разделы страницы — Changes in Collisions, Compatibility Mode.

Опция совпадения в режиме соперничества в опции игры

В наследственной системе столкновений все координаты ограниченного ящика округлены до целых и являются "исключительными", т.е. они исключат нижние и правые края маски обнаружения столкновения.

В нынешней системе столкновения предельные значения в ящике не округляются и используются как таковые, что означает, что столкновения являются более точными и ведут себя так, как того можно ожидать.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Movement_And_Collisions/Collisions/Collision_Compatibility_Mode.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Movement_And_Collisions/Collisions/Collision_Compatibility_Mode.htm)

<a id="p-193d5b8b39b5"></a>

## Collisions

При планировании движений или принятии решений по определенным действиям часто важно выяснить, происходят ли столкновения с другими объектами в определенных местах мира игры, и часто выбор функции правильного столкновения для работы является самой важной задачей. GameMaker имеет ряд встроенных функций, которые помогают вам правильно и в соответствии с потребностями вашего проекта справляться с столкновениями.

Разделы страницы — How To Check Collisions, Collisions With Objects, Collisions With Multiple Objects, Collisions With Tile Maps, Collision Mask Rotation &amp; Scaling, Bounding Boxes, Simple Collision Checking, Advanced Collision Checking, Collision Checking Without A Mask, Physics Collisions.

Самый простой способ проверки на столкновение с объектами - это использование place_meeting.

Это проверяет на столкновение только с объектом obj_rock.

Вы можете проверить на столкновение с несколькими объектами двумя способами:

Проверка на столкновение с объектом ограничивается пространством, в котором расположен контрольный экземпляр объекта, так что, например, объектный пример на слое дисплея UI не может вступать в коллизию с точками объекта, установленными на слое комнаты или на слое Viewport UI. Это относится как к событиям столкновения, так и к функциям столкновения.

TIP Рекомендуется использовать метод родительского контроля для проверки нескольких столкновений, поскольку один и тот же родитель может использовать несколько функций в ссылках без необходимости отслеживания массива.

ПРИМЕЧАНИЕ Ограничительный ящик - это не ось-присоединяющийся прямоугольник вокруг маски обнаружения столкновения, а скорее прямоугольник вокруг преобразуемой осевой коробки.

ПРИМЕЧАНИЕ Вы можете получить эти значения с помощью bbox_left, bbox_top, bbox_right и bbox_bottom переменных.

ПРИМЕЧАНИЕ, поскольку ограничивающая коробка инклюзивна (как пояснено выше), она всегда будет расширять 1 пиксель за свой нижний правый угол по сравнению с ограничивающимся ящиком рисунка спрайта. Например, смещение правого края изображения 16x16 будет составлять 15,0 (шестнадцатый пиксель при начале 0), однако экземпляр объекта, использующий этот рисунок спрайта, даст вам bbox_right из 16 (+ его положение X).

Это применяется только в том случае, если случай (и, следовательно, его маска) используется для проверки на столкновение.

ПРИМЕЧАНИЕ Функции collision_point и collision_line также являются исключениями, когда они не должны покрывать центр пикселя, но могут быть проверены в любом месте внутри пикселя. В приведенном выше примере проверка точки (15.99, 15.99) не могла бы вернуть true, но (16.0, 16.0).

ПРИМЕЧАНИЕ При использовании просмотра, который увеличивает часть комнаты, некоторые пиксели в комнате могут покрывать несколько пикселей в обзорном порту. Хотя эти пиксели могут показаться находящимися на виду, они могут не находиться в ударе в координатах комнаты.

ПРИМЕЧАНИЕ При проверке на столкновение между двумя объектами проверка осевого коробка производится только в том случае, если оба варианта объекта имеют спрайтное изображение с помощью маски "Rectangle". Если в одном из спринтных изображений используется маска "Rectandle with Rointation" или "Precise", то обе связующие коробки рассматриваются как поворачивающиеся.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Movement_And_Collisions/Collisions/Collisions.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Movement_And_Collisions/Collisions/Collisions.htm)

<a id="p-f88a1b55f92e"></a>

## collision_circle

Эта функция проверяет круглую зону вокруг точки столкновения с указанным(и) объектом(ями), объектные образцы данного объекта и/или картонные плитки и возвращает первый найденный результат.

[Сигнатура и параметры collision_circle](../API/Movement_And_Collisions.md#collision_circle)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Movement_And_Collisions/Collisions/collision_circle.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Movement_And_Collisions/Collisions/collision_circle.htm)

<a id="p-d3f6cfad9cc5"></a>

## collision_circle_list

Эта функция проверяет круглую зону вокруг точки столкновения с указанным(и) объектом(ями), объектные примеры данного объекта и/или картонные плитки. Она возвращает количество найденных результатов и добавляет их к данному списку DS.

[Сигнатура и параметры collision_circle_list](../API/Movement_And_Collisions.md#collision_circle_list)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Movement_And_Collisions/Collisions/collision_circle_list.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Movement_And_Collisions/Collisions/collision_circle_list.htm)

<a id="p-d859960f8a52"></a>

## collision_ellipse

Эта функция проверяет эллиптический район вокруг точки столкновения с данным(и) объектом(ами), объектными образцами данного объекта и/или картонными плитками и возвращает первый найденный результат.

[Сигнатура и параметры collision_ellipse](../API/Movement_And_Collisions.md#collision_ellipse)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Movement_And_Collisions/Collisions/collision_ellipse.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Movement_And_Collisions/Collisions/collision_ellipse.htm)

<a id="p-ed08265217ec"></a>

## collision_ellipse_list

Эта функция проверяет эллиптический район вокруг точки столкновения с указанным(и) объектом(ями), объектные примеры данного объекта и/или картонные плитки. Она возвращает количество найденных результатов и добавляет их к данному списку DS.

[Сигнатура и параметры collision_ellipse_list](../API/Movement_And_Collisions.md#collision_ellipse_list)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Movement_And_Collisions/Collisions/collision_ellipse_list.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Movement_And_Collisions/Collisions/collision_ellipse_list.htm)

<a id="p-2e5bc2cddd9a"></a>

## collision_line

Эта функция проверяет вдоль линии на столкновение с указанным(и) объектом(ями), объективом и/или картонной плиткой и возвращает первый найденный результат.

[Сигнатура и параметры collision_line](../API/Movement_And_Collisions.md#collision_line)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Movement_And_Collisions/Collisions/collision_line.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Movement_And_Collisions/Collisions/collision_line.htm)

<a id="p-cc7962950d0f"></a>

## collision_line_list

Эта функция проверяет вдоль линии на столкновение с указанным(и) объектом(ями), предметными образцами данного объекта и/или картонными плитками. Она возвращает количество найденных результатов и добавляет их к данному списку DS.

[Сигнатура и параметры collision_line_list](../API/Movement_And_Collisions.md#collision_line_list)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Movement_And_Collisions/Collisions/collision_line_list.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Movement_And_Collisions/Collisions/collision_line_list.htm)

<a id="p-29be19976595"></a>

## collision_point

Эта функция проверяет точку для столкновения с данным(и) объектом(ами), предметными образцами данного объекта и/или картонными плитками и возвращает первый найденный результат.

[Сигнатура и параметры collision_point](../API/Movement_And_Collisions.md#collision_point)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Movement_And_Collisions/Collisions/collision_point.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Movement_And_Collisions/Collisions/collision_point.htm)

<a id="p-9ab2b6a91c6c"></a>

## collision_point_list

Эта функция проверяет точку для столкновения с указанным(и) объектом(ами), объектными примерами данного объекта и/или картонными плитками. Она возвращает количество найденных результатов и добавляет их к данному списку DS.

[Сигнатура и параметры collision_point_list](../API/Movement_And_Collisions.md#collision_point_list)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Movement_And_Collisions/Collisions/collision_point_list.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Movement_And_Collisions/Collisions/collision_point_list.htm)

<a id="p-826cad579469"></a>

## collision_rectangle

Эта функция проверяет прямоугольную зону на столкновение с указанным(и) объектом(ями), объектные образцы данного объекта и/или картонные плитки и возвращает первый найденный результат.

[Сигнатура и параметры collision_rectangle](../API/Movement_And_Collisions.md#collision_rectangle)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Movement_And_Collisions/Collisions/collision_rectangle.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Movement_And_Collisions/Collisions/collision_rectangle.htm)

<a id="p-b92332cf8c06"></a>

## collision_rectangle_list

Эта функция проверяет прямоугольную зону на столкновение с указанным(и) объектом(ами), объектные примеры данного объекта и/или картонные плитки. Она возвращает количество найденных результатов и добавляет их к данному списку DS.

[Сигнатура и параметры collision_rectangle_list](../API/Movement_And_Collisions.md#collision_rectangle_list)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Movement_And_Collisions/Collisions/collision_rectangle_list.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Movement_And_Collisions/Collisions/collision_rectangle_list.htm)

<a id="p-b9f1538d89bf"></a>

## place_empty

Вы можете использовать эту функцию для проверки и определения того, будет ли случай вызова объекта вступать в коллизию с любым другим объектом объекта или со всеми примерами объекта в вашей игре. Для правильного разрешения этого столкновения в объекте, который запускает код, должна быть установлена действительный маска обнаружения столкновения (либо для самого изображения спрайта, либо через mask_index), и он будет регистрировать столкновения только с теми предметными примерами, которые также имеют действительные маски.

[Сигнатура и параметры place_empty](../API/Movement_And_Collisions.md#place_empty)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Movement_And_Collisions/Collisions/place_empty.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Movement_And_Collisions/Collisions/place_empty.htm)

<a id="p-21bbe84743c6"></a>

## place_free

Вы можете использовать эту функцию, чтобы проверить и проверить, будет ли случай вызова объекта вступать в коллизию с любым объектом, отмеченным как твердый в вашей игре.

[Сигнатура и параметры place_free](../API/Movement_And_Collisions.md#place_free)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Movement_And_Collisions/Collisions/place_free.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Movement_And_Collisions/Collisions/place_free.htm)

<a id="p-accefeddbd2b"></a>

## place_meeting

С помощью функции можно проверить положение для столкновения с другим случаем объекта, или все случайные примеры объекта, используя маску для обнаружения столкновения образца объекта, который управляет кодом.

[Сигнатура и параметры place_meeting](../API/Movement_And_Collisions.md#place_meeting)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Movement_And_Collisions/Collisions/place_meeting.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Movement_And_Collisions/Collisions/place_meeting.htm)

<a id="p-2ea63f79127b"></a>

## point_in_circle

Эта функция проверяется, если заданная точка находится в заданной зоне окружности. Если точка входит в определенный круг, функция возвращается true, в противном случае функция возвратит false.

[Сигнатура и параметры point_in_circle](../API/Movement_And_Collisions.md#point_in_circle)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Movement_And_Collisions/Collisions/point_in_circle.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Movement_And_Collisions/Collisions/point_in_circle.htm)

<a id="p-9a3bac3f8d14"></a>

## point_in_rectangle

Эта функция проверяется, если заданная точка находится в данной прямоугольной зоне. Если точка входит в определенный прямоугольник, функция возвращается true, в противном случае функция возвратит false.

[Сигнатура и параметры point_in_rectangle](../API/Movement_And_Collisions.md#point_in_rectangle)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Movement_And_Collisions/Collisions/point_in_rectangle.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Movement_And_Collisions/Collisions/point_in_rectangle.htm)

<a id="p-f6cb04950943"></a>

## point_in_triangle

Эта функция проверяет, если заданная точка находится в данной зоне треугольной линии. Если точка находится в определенном треугольнике, функция возвращается true, в противном случае функция возвратит false.

[Сигнатура и параметры point_in_triangle](../API/Movement_And_Collisions.md#point_in_triangle)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Movement_And_Collisions/Collisions/point_in_triangle.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Movement_And_Collisions/Collisions/point_in_triangle.htm)

<a id="p-d8d3a1b19f9b"></a>

## position_change

ВРЕМЕННО, начиная с GameMaker 2024.14, эта функция депретируется и может быть использована только в том случае, если включена "Allow instance_change" в разделе "Уничтожение поведения".

[Сигнатура и параметры position_change](../API/Movement_And_Collisions.md#position_change)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Movement_And_Collisions/Collisions/position_change.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Movement_And_Collisions/Collisions/position_change.htm)

<a id="p-7d42c0bc632b"></a>

## position_destroy

Эта функция просто уничтожает все случаи столкновения объекта с указанным положением. Коллизии основаны на маске образцов объекта, и если какая-либо часть маски пересекается с контрольной точкой, то функция уничтожит этот экземпляр объекта.

[Сигнатура и параметры position_destroy](../API/Movement_And_Collisions.md#position_destroy)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Movement_And_Collisions/Collisions/position_destroy.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Movement_And_Collisions/Collisions/position_destroy.htm)

<a id="p-3e5312a75d48"></a>

## position_empty

Эта функция проверяет, вступает ли данное положение в столкновение с каким-либо объектом при помощи действительной маски обнаружения столкновения в данном положении.

[Сигнатура и параметры position_empty](../API/Movement_And_Collisions.md#position_empty)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Movement_And_Collisions/Collisions/position_empty.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Movement_And_Collisions/Collisions/position_empty.htm)

<a id="p-23645d882a8a"></a>

## position_meeting

С помощью функции можно проверить положение для столкновения с другим объектом или со всеми объектами объекта. Когда вы используете эту функцию, вы проверяете одну точку в комнате для объекта или объекта.

[Сигнатура и параметры position_meeting](../API/Movement_And_Collisions.md#position_meeting)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Movement_And_Collisions/Collisions/position_meeting.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Movement_And_Collisions/Collisions/position_meeting.htm)

<a id="p-98b56989234e"></a>

## rectangle_in_circle

Эта функция проверяет прямоугольную зону, которую вы определяете, чтобы убедиться, что она либо не находится в момент столкновения, полностью в пределах пункта назначения, либо просто касается определенной зоны окружности. Если она не касается вообще функции, то она возвращается 0, если источник полностью находится в пределах пункта назначения, она возвращается 1 и если они просто перекрываются, то она возвращается 2.

[Сигнатура и параметры rectangle_in_circle](../API/Movement_And_Collisions.md#rectangle_in_circle)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Movement_And_Collisions/Collisions/rectangle_in_circle.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Movement_And_Collisions/Collisions/rectangle_in_circle.htm)

<a id="p-911177afa311"></a>

## rectangle_in_rectangle

Эта функция будет проверять две прямоугольные области, которые вы определяете, не находится ли исходный прямоугольник в момент столкновения, полностью в пределах прямоугольника назначения или просто прикоснувшись к нему. Если они не касаются функции, то возвращают 0, если источник полностью находится в месте назначения, то он возвращается 1, и если они просто перекрываются, то он возвращается 2.

[Сигнатура и параметры rectangle_in_rectangle](../API/Movement_And_Collisions.md#rectangle_in_rectangle)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Movement_And_Collisions/Collisions/rectangle_in_rectangle.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Movement_And_Collisions/Collisions/rectangle_in_rectangle.htm)

<a id="p-baf5e9d474f4"></a>

## rectangle_in_triangle

Эта функция проверяет прямоугольную зону, которая вы определяете, не находится ли она в момент столкновения, полностью в пределах пункта назначения или просто касается определенной зоны треугольной линии. Если она не касается вообще функции, то она возвращается 0, если источник полностью находится в пункте назначения, она возвращается 1 и если они просто перекрываются, то она возвращается 2.

[Сигнатура и параметры rectangle_in_triangle](../API/Movement_And_Collisions.md#rectangle_in_triangle)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Movement_And_Collisions/Collisions/rectangle_in_triangle.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Movement_And_Collisions/Collisions/rectangle_in_triangle.htm)

<a id="p-a5e48f4036f0"></a>

## Motion Planning

Во многих играх вы хотите, чтобы оппоненты, враги НПК, взаимодействовали с игроком и демонстрировали определенный интеллект при движении, т.е. вы хотите, чтобы они избегали препятствий, планировали маршруты и, как правило, не попадались на все пути!

Разделы страницы — Linear Functions, Potential Functions, Grid Functions.

Планирование движения в GameMaker году регулируется функциями mp_*, которые сами по себе подразделяются на следующие три группы:

Эта функция пытается рассчитать путь без столкновения для объекта.

Это основные функции, которые можно избежать и которые полезны для простой ИИ.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Movement_And_Collisions/Motion_Planning/Motion_Planning.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Movement_And_Collisions/Motion_Planning/Motion_Planning.htm)

<a id="p-71c4e072a8df"></a>

## mp_grid_add_cell

Эта функция обозначает отдельную клетку в данной MP-сети как "запрещенную" что означает, что функции поиска пути никогда не пересекут ее. Теперь, обычно вы работаете в координатах x/y комнаты, а не в координатах MP-камер.

[Сигнатура и параметры mp_grid_add_cell](../API/Movement_And_Collisions.md#mp_grid_add_cell)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Movement_And_Collisions/Motion_Planning/mp_grid_add_cell.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Movement_And_Collisions/Motion_Planning/mp_grid_add_cell.htm)

<a id="p-e5d31055751a"></a>

## mp_grid_add_instances

В этой функции используется маска для обнаружения столкновения объекта (определяемая свойствами скрипта или индексом маски вызова объекта) для обозначения клеток как запрещенных или не в сети MP, где запрещенные клетки не могут пересекаться ни одной из функций определения пути. Вы можете указать в функции, следует ли рассматривать точные столкновения, и запрещенные клетки будут меняться в зависимости от этой настройки.

[Сигнатура и параметры mp_grid_add_instances](../API/Movement_And_Collisions.md#mp_grid_add_instances)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Movement_And_Collisions/Motion_Planning/mp_grid_add_instances.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Movement_And_Collisions/Motion_Planning/mp_grid_add_instances.htm)

<a id="p-dc8568a5ab9d"></a>

## mp_grid_add_rectangle

Эта функция берет прямоугольник в координатах комнат и обозначает все ячейки сетки MP, которые "прикасаются" к этому прямоугольнику как запрещенные, что означает, что функции определения путей не могут пересекать их.

[Сигнатура и параметры mp_grid_add_rectangle](../API/Movement_And_Collisions.md#mp_grid_add_rectangle)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Movement_And_Collisions/Motion_Planning/mp_grid_add_rectangle.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Movement_And_Collisions/Motion_Planning/mp_grid_add_rectangle.htm)

<a id="p-3097fc4cc8cf"></a>

## mp_grid_clear_all

Эта функция очищает MP-сеть от всех "запрещенных" клеток.

[Сигнатура и параметры mp_grid_clear_all](../API/Movement_And_Collisions.md#mp_grid_clear_all)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Movement_And_Collisions/Motion_Planning/mp_grid_clear_all.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Movement_And_Collisions/Motion_Planning/mp_grid_clear_all.htm)

<a id="p-a167e8c35790"></a>

## mp_grid_clear_cell

Эта функция очищает конкретную "клетку" сетки MP. Клетки рассчитываются не как координаты комнат, а скорее как координаты сетки, где (0, 0) является верхним левым углом сетки.

[Сигнатура и параметры mp_grid_clear_cell](../API/Movement_And_Collisions.md#mp_grid_clear_cell)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Movement_And_Collisions/Motion_Planning/mp_grid_clear_cell.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Movement_And_Collisions/Motion_Planning/mp_grid_clear_cell.htm)

<a id="p-02f1455fc379"></a>

## mp_grid_clear_rectangle

С помощью функции можно определить область в координатах комнат, которая затем очистит соответствующие клетки в заданной MP-сети. Даже если клетка частично попадает в определенную прямоугольную область, она будет очищена.

[Сигнатура и параметры mp_grid_clear_rectangle](../API/Movement_And_Collisions.md#mp_grid_clear_rectangle)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Movement_And_Collisions/Motion_Planning/mp_grid_clear_rectangle.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Movement_And_Collisions/Motion_Planning/mp_grid_clear_rectangle.htm)

<a id="p-c92661d2f312"></a>

## mp_grid_create

Эта функция создает MP-сеть для функций планирования движения.

[Сигнатура и параметры mp_grid_create](../API/Movement_And_Collisions.md#mp_grid_create)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Movement_And_Collisions/Motion_Planning/mp_grid_create.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Movement_And_Collisions/Motion_Planning/mp_grid_create.htm)

<a id="p-a5296ac6a3dd"></a>

## mp_grid_destroy

Эта функция уничтожает указанную MP-сеть и освобождает используемую ею память. Важно, чтобы вы называл это, когда MP-сеть будет закончена или вы потенциально сможете получить утечку памяти, что означает, что ваша игра замедлится во времени и в конечном итоге разобьется.

[Сигнатура и параметры mp_grid_destroy](../API/Movement_And_Collisions.md#mp_grid_destroy)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Movement_And_Collisions/Motion_Planning/mp_grid_destroy.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Movement_And_Collisions/Motion_Planning/mp_grid_destroy.htm)

<a id="p-b7df16db3452"></a>

## mp_grid_draw

Эта функция нарисует указанную MP-сеть, отметив свободные клетки как зеленые и запрещенные клетки как красные.

[Сигнатура и параметры mp_grid_draw](../API/Movement_And_Collisions.md#mp_grid_draw)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Movement_And_Collisions/Motion_Planning/mp_grid_draw.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Movement_And_Collisions/Motion_Planning/mp_grid_draw.htm)

<a id="p-a486ee46df5d"></a>

## mp_grid_get_cell

Эта функция возвращает, установлен ли MP- квадрат сеточной ячейки как занятой или нет. Если она была занята или проверяемое положение выходит из границ сетки, функция возвращается -1, иначе она возвратит 0.

[Сигнатура и параметры mp_grid_get_cell](../API/Movement_And_Collisions.md#mp_grid_get_cell)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Movement_And_Collisions/Motion_Planning/mp_grid_get_cell.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Movement_And_Collisions/Motion_Planning/mp_grid_get_cell.htm)

<a id="p-00acc3d0d8f5"></a>

## mp_grid_path

Эта функция создает путь, который будет проходить через данную сетку MP от начальной точки до финальной точки, избегая любых препятствий, которые были добавлены в сетку.

[Сигнатура и параметры mp_grid_path](../API/Movement_And_Collisions.md#mp_grid_path)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Movement_And_Collisions/Motion_Planning/mp_grid_path.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Movement_And_Collisions/Motion_Planning/mp_grid_path.htm)

<a id="p-54c2acc1fb95"></a>

## mp_grid_to_ds_grid

Эта функция копирует указанную сетку MP в сетку DS.

[Сигнатура и параметры mp_grid_to_ds_grid](../API/Movement_And_Collisions.md#mp_grid_to_ds_grid)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Movement_And_Collisions/Motion_Planning/mp_grid_to_ds_grid.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Movement_And_Collisions/Motion_Planning/mp_grid_to_ds_grid.htm)

<a id="p-54c972031517"></a>

## mp_linear_path

Эта функция вычисляет прямой путь от текущей позиции объекта до заданной целевой позиции. Путь может быть заблокирован всеми точками объекта или только твердыми.

[Сигнатура и параметры mp_linear_path](../API/Movement_And_Collisions.md#mp_linear_path)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Movement_And_Collisions/Motion_Planning/mp_linear_path.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Movement_And_Collisions/Motion_Planning/mp_linear_path.htm)

<a id="p-5dcb4678b31b"></a>

## mp_linear_path_object

Эта функция вычисляет прямой путь от текущей позиции объекта в заданное положение цели. Путь может быть блокирован в случае объекта, в отдельном случае объекта или во всех случаях объекта.

[Сигнатура и параметры mp_linear_path_object](../API/Movement_And_Collisions.md#mp_linear_path_object)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Movement_And_Collisions/Motion_Planning/mp_linear_path_object.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Movement_And_Collisions/Motion_Planning/mp_linear_path_object.htm)

<a id="p-0a601bc19dda"></a>

## mp_linear_step

С этой функцией вы приказываете объекту сделать "шаж" к заданному положению цели. Объект может остановиться при столкновении со всеми или только твердыми точками объекта.

[Сигнатура и параметры mp_linear_step](../API/Movement_And_Collisions.md#mp_linear_step)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Movement_And_Collisions/Motion_Planning/mp_linear_step.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Movement_And_Collisions/Motion_Planning/mp_linear_step.htm)

<a id="p-61265262a2b0"></a>

## mp_linear_step_object

С этой функцией вы приказываете объекту сделать "шаж" к заданному положению цели. Объект может остановиться при столкновении со случаями объекта данного объекта, с одной точкой объекта или со всеми точками объекта.

[Сигнатура и параметры mp_linear_step_object](../API/Movement_And_Collisions.md#mp_linear_step_object)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Movement_And_Collisions/Motion_Planning/mp_linear_step_object.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Movement_And_Collisions/Motion_Planning/mp_linear_step_object.htm)

<a id="p-bb32aaf1b10a"></a>

## mp_potential_path

Эта функция вычисляет путь для объекта от его текущего положения и ориентации к позиции, определенной xgoal,y goal аргументации.

[Сигнатура и параметры mp_potential_path](../API/Movement_And_Collisions.md#mp_potential_path)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Movement_And_Collisions/Motion_Planning/mp_potential_path.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Movement_And_Collisions/Motion_Planning/mp_potential_path.htm)

<a id="p-8c6d6eec9f8d"></a>

## mp_potential_path_object

Эта функция вычисляет путь для объекта от его текущего положения и ориентации к положению, указанному xgoal, y goal аргументации.

[Сигнатура и параметры mp_potential_path_object](../API/Movement_And_Collisions.md#mp_potential_path_object)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Movement_And_Collisions/Motion_Planning/mp_potential_path_object.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Movement_And_Collisions/Motion_Planning/mp_potential_path_object.htm)

<a id="p-135d454198dd"></a>

## mp_potential_settings

Эта функция устанавливает параметры, используемые для функций mp_potential_*.

[Сигнатура и параметры mp_potential_settings](../API/Movement_And_Collisions.md#mp_potential_settings)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Movement_And_Collisions/Motion_Planning/mp_potential_settings.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Movement_And_Collisions/Motion_Planning/mp_potential_settings.htm)

<a id="p-2fdb4a184084"></a>

## mp_potential_step

Эта функция позволяет объекту сделать шаг в направлении конкретного положения, определяемого целью xgoal/y, и при этом попытаться избежать препятствий.

[Сигнатура и параметры mp_potential_step](../API/Movement_And_Collisions.md#mp_potential_step)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Movement_And_Collisions/Motion_Planning/mp_potential_step.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Movement_And_Collisions/Motion_Planning/mp_potential_step.htm)

<a id="p-f268e5907933"></a>

## mp_potential_step_object

Эта функция позволяет объекту сделать шаг в направлении конкретного положения, определяемого целью xgoal/y, и при этом попытаться избежать препятствий.

[Сигнатура и параметры mp_potential_step_object](../API/Movement_And_Collisions.md#mp_potential_step_object)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Movement_And_Collisions/Motion_Planning/mp_potential_step_object.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Movement_And_Collisions/Motion_Planning/mp_potential_step_object.htm)

<a id="p-550d42a7e651"></a>

## Movement

В любой игре движение и позиция имеют первостепенное значение, и поэтому GameMaker имеет полный выбор функций для решения каждой ситуации.

Разделы страницы — Instance Variables, Functions.

Двумя основными способами перемещения объекта являются либо установка фактического положения, либо вектор скорости/направления, и это может быть сделано либо с использованием встроенных параметров объекта, либо с использованием конкретных функций перемещения.

Все следующие переменные включены в каждый экземпляр объекта, и их можно прочитать и модифицировать для изменения различных моделей поведения при движении объекта (они будут влиять на скорость и направления векторов):

За исключением упомянутых выше переменных, вы можете также установить объектную позицию непосредственно с помощью следующего:

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Movement_And_Collisions/Movement/Movement.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Movement_And_Collisions/Movement/Movement.htm)

<a id="p-327ad03686ea"></a>

## motion_add

Эта функция ускоряет экземпляр объекта при заданной скорости в данном направлении.

[Сигнатура и параметры motion_add](../API/Movement_And_Collisions.md#motion_add)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Movement_And_Collisions/Movement/motion_add.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Movement_And_Collisions/Movement/motion_add.htm)

<a id="p-ba08fd083e60"></a>

## motion_set

Данная функция устанавливает новое направление движения и новую скорость в объекте, осуществляющем код. Заметьте, что это не добавляет к объекту текущую скорость и направление (чтобы вы использовали motion_add()), а скорее заставляет его к новым настройкам.

[Сигнатура и параметры motion_set](../API/Movement_And_Collisions.md#motion_set)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Movement_And_Collisions/Movement/motion_set.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Movement_And_Collisions/Movement/motion_set.htm)

<a id="p-1163c4d6ba41"></a>

## move_and_collide

Эта функция двигает объект на заданное расстояние по осям X и Y, избегая при этом данного объекта или картофеля.

[Сигнатура и параметры move_and_collide](../API/Movement_And_Collisions.md#move_and_collide)

Разделы страницы — obj Argument, How Does It Work?, Speed Limit.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Movement_And_Collisions/Movement/move_and_collide.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Movement_And_Collisions/Movement/move_and_collide.htm)

<a id="p-66b140c96f89"></a>

## move_bounce_all

С помощью функции можно заказать экземпляр объекта для отскакивания всех объектов в комнате, за исключением тех, которые не имеют спринтного изображения или индекса маски. Вы также можете сказать ему, чтобы он использовал точную проверку столкновения при включении, но знайте, что это требует, чтобы все объектные примеры были включены в точные маски и значительно замедлит вашу игру, когда много объектов связано с объемом обработки, которое нужно сделать.

[Сигнатура и параметры move_bounce_all](../API/Movement_And_Collisions.md#move_bounce_all)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Movement_And_Collisions/Movement/move_bounce_all.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Movement_And_Collisions/Movement/move_bounce_all.htm)

<a id="p-cdebcb972996"></a>

## move_bounce_solid

С помощью функции можно заказать экземпляр объекта, чтобы отскакивать только те примеры объекта, которые обозначены как твердые внутри комнаты. Вы также можете сказать ему, чтобы он использовал точную проверку столкновения при включении, но знайте, что это требует, чтобы все экземпляры объекта были включены в точные маски, и значительно замедлит вашу игру, когда существует множество случайностей объекта из-за объема обработки, которое необходимо сделать.

[Сигнатура и параметры move_bounce_solid](../API/Movement_And_Collisions.md#move_bounce_solid)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Movement_And_Collisions/Movement/move_bounce_solid.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Movement_And_Collisions/Movement/move_bounce_solid.htm)

<a id="p-ad6115a18ef6"></a>

## move_contact_all

Эта функция двигает объект, запускающий код, определенное число пикселей в заданном направлении до тех пор, пока он не встретит любой другой объект с действительной маской. Вы можете использовать -1 или 0 для maxdist по умолчанию 1000px, т.е. GameMaker будет постоянно двигать объект в 1 000 пикселей до тех пор, пока он не выйдет из столкновения.

[Сигнатура и параметры move_contact_all](../API/Movement_And_Collisions.md#move_contact_all)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Movement_And_Collisions/Movement/move_contact_all.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Movement_And_Collisions/Movement/move_contact_all.htm)

<a id="p-6a6dbc983dd7"></a>

## move_contact_solid

Эта функция двигает объектный случай, запускающий код, определенное число пикселей в заданном направлении до тех пор, пока он не достигнет объектного примера с твердым флагом true. Вы можете использовать -1 или 0 для максиста по умолчанию 1000px, т.е. GameMaker будет постоянно двигать объект в 1 000 пикселей, пока он не выйдет из столкновения.

[Сигнатура и параметры move_contact_solid](../API/Movement_And_Collisions.md#move_contact_solid)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Movement_And_Collisions/Movement/move_contact_solid.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Movement_And_Collisions/Movement/move_contact_solid.htm)

<a id="p-23457c1ca27e"></a>

## move_outside_all

С помощью функции можно сказать объекту, чтобы он выезжал из столкновения в любом направлении и любое число пикселей для каждой ступеньки, с значением -1 или 0 для максиста по умолчанию 1000px, т.е. GameMaker будет постоянно двигать экземпляр объекта на 1 000 пикселей до тех пор, пока он не выйдет из столкновения.

[Сигнатура и параметры move_outside_all](../API/Movement_And_Collisions.md#move_outside_all)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Movement_And_Collisions/Movement/move_outside_all.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Movement_And_Collisions/Movement/move_outside_all.htm)

<a id="p-15a8ae0cb896"></a>

## move_outside_solid

С помощью функции можно сказать объекту, чтобы он выходил из столкновения с любым объектом, помеченным как твердый в любом направлении, и любым количеством пикселей каждой ступеньки, с значением -1 или 0 для максиста по умолчанию 1000px, т.е. GameMaker будет постоянно двигать объект в 1 000 пикселей до тех пор, пока он не выйдет из столкновения.

[Сигнатура и параметры move_outside_solid](../API/Movement_And_Collisions.md#move_outside_solid)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Movement_And_Collisions/Movement/move_outside_solid.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Movement_And_Collisions/Movement/move_outside_solid.htm)

<a id="p-46aec0e7a0ba"></a>

## move_random

С помощью функции можно установить объект в любой точке комнаты, но привести его в соответствие с "невидимой" сеткой. Таким образом, значение 32 для hsnap и vsnap установит объектную сетку в случайное положение, которое соответствует сетке 32x32 квадратов. Вы можете установить эти значения на 1, чтобы получить место где угодно в комнате.

[Сигнатура и параметры move_random](../API/Movement_And_Collisions.md#move_random)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Movement_And_Collisions/Movement/move_random.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Movement_And_Collisions/Movement/move_random.htm)

<a id="p-e032c85ffc6e"></a>

## move_snap

Данная функция используется для "отмывания" объекта к сетке определенного размера. Она будет сдвинута до ближайшего соответствующего положения на "невидимой" сетке, которое определяют значения hsnap и vsnap.

[Сигнатура и параметры move_snap](../API/Movement_And_Collisions.md#move_snap)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Movement_And_Collisions/Movement/move_snap.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Movement_And_Collisions/Movement/move_snap.htm)

<a id="p-5e06e75d143a"></a>

## move_towards_point

Эта функция просто говорит объекту, осуществляющему код, двигаться к заданной точке с установленной скоростью. Помните, что вы должны указывать ему, что делать, когда он попадет туда, так как он не остановится сам по себе.

[Сигнатура и параметры move_towards_point](../API/Movement_And_Collisions.md#move_towards_point)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Movement_And_Collisions/Movement/move_towards_point.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Movement_And_Collisions/Movement/move_towards_point.htm)

<a id="p-b38599afcb53"></a>

## move_wrap

Эта функция будет автоматически "упаковывать" объект, который оставил комнату на горизонтальной или вертикальной (или обеих) оси. Вы можете указать расстояние за краями комнаты для этого, и когда объект переместится за пределы этого поля GameMaker, автоматически завернет его обратно в комнату с другой стороны.

[Сигнатура и параметры move_wrap](../API/Movement_And_Collisions.md#move_wrap)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Movement_And_Collisions/Movement/move_wrap.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Movement_And_Collisions/Movement/move_wrap.htm)

<a id="p-5fe9e0609958"></a>

## place_snapped

С помощью функции можно проверить и проверить, соответствует ли происхождение объекта (его положение x и y) сетке значениям hsnap и vsnap, указанным вами.

[Сигнатура и параметры place_snapped](../API/Movement_And_Collisions.md#place_snapped)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Movement_And_Collisions/Movement/place_snapped.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Movement_And_Collisions/Movement/place_snapped.htm)

<a id="p-378f81116189"></a>

## Movement And Collisions

GameMaker имеет большое количество способов, с помощью которых вы можете перемещать примеры объектов в вашей комнате игры, от установки векторов скорости и направления до простого "замены" объекта в определенном положении, а также с использованием более сложных методов, таких как поиск путей. Существует также большое число различных методов обнаружения столкновений между двумя вариантами объектов, которые вы выбираете будет в значительной степени зависеть от типа игры, которую вы делаете, и конкретной ситуации, в которой вы должны использовать функции столкновения.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Movement_And_Collisions/Movement_And_Collisions.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Movement_And_Collisions/Movement_And_Collisions.htm)
