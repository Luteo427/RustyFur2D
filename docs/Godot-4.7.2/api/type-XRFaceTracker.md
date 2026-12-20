# XRFaceTracker

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [XRTracker](type-XRTracker.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/XRFaceTracker.xml)

Отслеживаемое лицо.

Экземпляр этого объекта представляет отслеживаемое лицо и соответствующие ему формы смешивания. Формы смешивания берутся из стандарта [Unified Expressions](https://docs.vrcft.io/docs/tutorial-avatars/tutorial-avatars-extras/unified-blendshapes) и содержат расширенные сведения и визуальные элементы для каждой формы смешивания. Кроме того, страница [Сравнение стандартов отслеживания](https://docs.vrcft.io/docs/tutorial-avatars/tutorial-avatars-extras/compatibility/overview) документирует связь между унифицированными выражениями и другими стандартами.
По мере включения трекеров лиц они регистрируются на [XRServer](type-XRServer.md).

**experimental** 

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [XR documentation index](../manual/tutorials/xr/index.html)

## Методы

<a id="entry-b5d33f67a8d0f8"></a>

### `get_blend_shape(blend_shape: int) → float`

[xr_face_tracker.cpp, строка 196](../source/servers/eb66ae5d2015bd.html#f2)

Модификаторы `const`

Аргумент `blend_shape` · Перечисление `XRFaceTracker.BlendShapeEntry`

Возвращает запрошенный вес формы смешивания граней.

<a id="entry-44fe88cc889c4a"></a>

### `set_blend_shape(blend_shape: int, weight: float) → void`

[xr_face_tracker.cpp, строка 204](../source/servers/eb66ae5d2015bd.html#f3)

Аргумент `blend_shape` · Перечисление `XRFaceTracker.BlendShapeEntry`

Устанавливает вес формы смешивания лица.

## Свойства

<a id="entry-b2aac842f7d4ee"></a>

### `blend_shapes`

Тип `PackedFloat32Array` · Запись `set_blend_shapes` · Чтение `get_blend_shapes` · По умолчанию `PackedFloat32Array()`

Массив весов форм смешивания граней с индексами, соответствующими перечислению `BlendShapeEntry`.

<a id="entry-0167bf8ad0e734"></a>

### `type`

Тип `int` · Запись `set_tracker_type` · Чтение `get_tracker_type` · Переопределяет `XRTracker` · Перечисление `XRServer.TrackerType` · По умолчанию `64`

Свойство унаследовано от [XRTracker](type-XRTracker.md). Здесь приведено значение для XRFaceTracker.

Тип трекера.

## Константы и перечисления

<a id="entry-6e32a4955aeeee"></a>

### `FT_EYE_LOOK_OUT_RIGHT`

Значение `0` · Перечисление `BlendShapeEntry`

Правый глаз смотрит наружу.

<a id="entry-222d0b12fddb90"></a>

### `FT_EYE_LOOK_IN_RIGHT`

Значение `1` · Перечисление `BlendShapeEntry`

Правый глаз смотрит внутрь.

<a id="entry-35dac713f36f06"></a>

### `FT_EYE_LOOK_UP_RIGHT`

Значение `2` · Перечисление `BlendShapeEntry`

Правый глаз смотрит вверх.

<a id="entry-76303e3cbe61ce"></a>

### `FT_EYE_LOOK_DOWN_RIGHT`

Значение `3` · Перечисление `BlendShapeEntry`

Правый глаз смотрит вниз.

<a id="entry-91612d6f2e2659"></a>

### `FT_EYE_LOOK_OUT_LEFT`

Значение `4` · Перечисление `BlendShapeEntry`

Левый глаз смотрит наружу.

<a id="entry-7b303b236edccf"></a>

### `FT_EYE_LOOK_IN_LEFT`

Значение `5` · Перечисление `BlendShapeEntry`

Левый глаз смотрит внутрь.

<a id="entry-9905bd0c146236"></a>

### `FT_EYE_LOOK_UP_LEFT`

Значение `6` · Перечисление `BlendShapeEntry`

Левый глаз смотрит вверх.

<a id="entry-aed5ddc4570eb6"></a>

### `FT_EYE_LOOK_DOWN_LEFT`

Значение `7` · Перечисление `BlendShapeEntry`

Левый глаз смотрит вниз.

<a id="entry-ef3ae479d87bf9"></a>

### `FT_EYE_CLOSED_RIGHT`

Значение `8` · Перечисление `BlendShapeEntry`

Закрывает правое веко.

<a id="entry-f7fc00f44a6cee"></a>

### `FT_EYE_CLOSED_LEFT`

Значение `9` · Перечисление `BlendShapeEntry`

Закрывает левое веко.

<a id="entry-0f5f37eb192455"></a>

### `FT_EYE_SQUINT_RIGHT`

Значение `10` · Перечисление `BlendShapeEntry`

Сжимает мышцы правой глазницы.

<a id="entry-0d06a999ba80d6"></a>

### `FT_EYE_SQUINT_LEFT`

Значение `11` · Перечисление `BlendShapeEntry`

Сжимает мышцы левой глазницы.

<a id="entry-4cc36157577cd6"></a>

### `FT_EYE_WIDE_RIGHT`

Значение `12` · Перечисление `BlendShapeEntry`

Правое веко расширяется сверх расслабленного состояния.

<a id="entry-43f46aa010e3c8"></a>

### `FT_EYE_WIDE_LEFT`

Значение `13` · Перечисление `BlendShapeEntry`

Левое веко расширяется сверх расслабленного состояния.

<a id="entry-d0b03cb29b43a3"></a>

### `FT_EYE_DILATION_RIGHT`

Значение `14` · Перечисление `BlendShapeEntry`

Расширяет зрачок правого глаза.

<a id="entry-f183710b7b9b34"></a>

### `FT_EYE_DILATION_LEFT`

Значение `15` · Перечисление `BlendShapeEntry`

Расширяет зрачок левого глаза.

<a id="entry-af6451c1aa5415"></a>

### `FT_EYE_CONSTRICT_RIGHT`

Значение `16` · Перечисление `BlendShapeEntry`

Сужает зрачок правого глаза.

<a id="entry-27b874a8ff75b8"></a>

### `FT_EYE_CONSTRICT_LEFT`

Значение `17` · Перечисление `BlendShapeEntry`

Сужает зрачок левого глаза.

<a id="entry-77a60e556af03a"></a>

### `FT_BROW_PINCH_RIGHT`

Значение `18` · Перечисление `BlendShapeEntry`

Правая бровь приподнята.

<a id="entry-5b658c6f072c93"></a>

### `FT_BROW_PINCH_LEFT`

Значение `19` · Перечисление `BlendShapeEntry`

Левая бровь приподнята.

<a id="entry-de8ac2b303f809"></a>

### `FT_BROW_LOWERER_RIGHT`

Значение `20` · Перечисление `BlendShapeEntry`

Внешняя часть правой брови опущена.

<a id="entry-2248ca06b44ad4"></a>

### `FT_BROW_LOWERER_LEFT`

Значение `21` · Перечисление `BlendShapeEntry`

Внешняя часть левой брови опущена.

<a id="entry-a1c6fe7503598b"></a>

### `FT_BROW_INNER_UP_RIGHT`

Значение `22` · Перечисление `BlendShapeEntry`

Внутренняя часть правой брови приподнята.

<a id="entry-e55e1b4fd6cfa0"></a>

### `FT_BROW_INNER_UP_LEFT`

Значение `23` · Перечисление `BlendShapeEntry`

Внутренняя часть левой брови приподнята.

<a id="entry-c0b2a427b25be0"></a>

### `FT_BROW_OUTER_UP_RIGHT`

Значение `24` · Перечисление `BlendShapeEntry`

Внешняя часть правой брови приподнята.

<a id="entry-3e2520809f6fea"></a>

### `FT_BROW_OUTER_UP_LEFT`

Значение `25` · Перечисление `BlendShapeEntry`

Внешняя часть левой брови приподнята.

<a id="entry-e6769bda6d7c74"></a>

### `FT_NOSE_SNEER_RIGHT`

Значение `26` · Перечисление `BlendShapeEntry`

Правая сторона лица усмехается.

<a id="entry-fd412076df1a21"></a>

### `FT_NOSE_SNEER_LEFT`

Значение `27` · Перечисление `BlendShapeEntry`

Левая сторона лица усмехается.

<a id="entry-d6a77cc23b5aca"></a>

### `FT_NASAL_DILATION_RIGHT`

Значение `28` · Перечисление `BlendShapeEntry`

Правый носовой канал расширяется.

<a id="entry-80837d01066f12"></a>

### `FT_NASAL_DILATION_LEFT`

Значение `29` · Перечисление `BlendShapeEntry`

Левый носовой канал расширяется.

<a id="entry-e348129099ad5a"></a>

### `FT_NASAL_CONSTRICT_RIGHT`

Значение `30` · Перечисление `BlendShapeEntry`

Сужение правого носового канала.

<a id="entry-209477e4ab514a"></a>

### `FT_NASAL_CONSTRICT_LEFT`

Значение `31` · Перечисление `BlendShapeEntry`

Сужение носового канала с левой стороны.

<a id="entry-4d81f5633858a3"></a>

### `FT_CHEEK_SQUINT_RIGHT`

Значение `32` · Перечисление `BlendShapeEntry`

Поднимает правую щеку.

<a id="entry-397f81f65ef19d"></a>

### `FT_CHEEK_SQUINT_LEFT`

Значение `33` · Перечисление `BlendShapeEntry`

Поднимает левую щеку.

<a id="entry-7ab9c0fe328f2f"></a>

### `FT_CHEEK_PUFF_RIGHT`

Значение `34` · Перечисление `BlendShapeEntry`

Раздувает правую щеку.

<a id="entry-7e14d5068adda8"></a>

### `FT_CHEEK_PUFF_LEFT`

Значение `35` · Перечисление `BlendShapeEntry`

Раздувает левую щеку.

<a id="entry-b68e85df035cd2"></a>

### `FT_CHEEK_SUCK_RIGHT`

Значение `36` · Перечисление `BlendShapeEntry`

Втягивает правую щеку.

<a id="entry-c28838ffad3a63"></a>

### `FT_CHEEK_SUCK_LEFT`

Значение `37` · Перечисление `BlendShapeEntry`

Втягивает левую щеку.

<a id="entry-72b996407e2b51"></a>

### `FT_JAW_OPEN`

Значение `38` · Перечисление `BlendShapeEntry`

Открывает челюсть.

<a id="entry-19c3e65d70b1a8"></a>

### `FT_MOUTH_CLOSED`

Значение `39` · Перечисление `BlendShapeEntry`

Закрывает рот.

<a id="entry-1546c3f166493d"></a>

### `FT_JAW_RIGHT`

Значение `40` · Перечисление `BlendShapeEntry`

Смещает челюстную кость вправо.

<a id="entry-49e369dda7beac"></a>

### `FT_JAW_LEFT`

Значение `41` · Перечисление `BlendShapeEntry`

Смещает челюстную кость влево.

<a id="entry-81b2910a61d543"></a>

### `FT_JAW_FORWARD`

Значение `42` · Перечисление `BlendShapeEntry`

Выдвигает челюстную кость вперед.

<a id="entry-e08d92fe94c6ae"></a>

### `FT_JAW_BACKWARD`

Значение `43` · Перечисление `BlendShapeEntry`

Отодвигает челюстную кость назад.

<a id="entry-0b2f72eb5a0ba8"></a>

### `FT_JAW_CLENCH`

Значение `44` · Перечисление `BlendShapeEntry`

Напрягает мышцы челюсти.

<a id="entry-16180218dd68f7"></a>

### `FT_JAW_MANDIBLE_RAISE`

Значение `45` · Перечисление `BlendShapeEntry`

Поднимает челюстную кость.

<a id="entry-2eca216ef77081"></a>

### `FT_LIP_SUCK_UPPER_RIGHT`

Значение `46` · Перечисление `BlendShapeEntry`

Верхняя правая часть губы приподнята.

<a id="entry-dfb0795325e983"></a>

### `FT_LIP_SUCK_UPPER_LEFT`

Значение `47` · Перечисление `BlendShapeEntry`

Верхняя левая часть губы приподнята.

<a id="entry-85979ca829f9c1"></a>

### `FT_LIP_SUCK_LOWER_RIGHT`

Значение `48` · Перечисление `BlendShapeEntry`

Нижняя правая часть губы втянута в рот.

<a id="entry-4ae0261f1bcee5"></a>

### `FT_LIP_SUCK_LOWER_LEFT`

Значение `49` · Перечисление `BlendShapeEntry`

Нижняя левая часть губы заправлена в рот.

<a id="entry-2435bfdab2fcf7"></a>

### `FT_LIP_SUCK_CORNER_RIGHT`

Значение `50` · Перечисление `BlendShapeEntry`

Уголок правой губы загибается внутрь рта.

<a id="entry-d6b5c9ac6dd0bd"></a>

### `FT_LIP_SUCK_CORNER_LEFT`

Значение `51` · Перечисление `BlendShapeEntry`

Уголок левой губы загибается внутрь рта.

<a id="entry-a6f9d7a9bb8964"></a>

### `FT_LIP_FUNNEL_UPPER_RIGHT`

Значение `52` · Перечисление `BlendShapeEntry`

Верхняя правая часть губы выпячивается в виде воронки.

<a id="entry-b83a17feb9fbbe"></a>

### `FT_LIP_FUNNEL_UPPER_LEFT`

Значение `53` · Перечисление `BlendShapeEntry`

Верхняя левая часть губы выпячивается в виде воронки.

<a id="entry-f9451300651e6f"></a>

### `FT_LIP_FUNNEL_LOWER_RIGHT`

Значение `54` · Перечисление `BlendShapeEntry`

Нижняя правая часть губы выпячивается в воронку.

<a id="entry-7a9825fcd161cf"></a>

### `FT_LIP_FUNNEL_LOWER_LEFT`

Значение `55` · Перечисление `BlendShapeEntry`

Нижняя левая часть губы выпячивается в виде воронки.

<a id="entry-e25f4c6f846980"></a>

### `FT_LIP_PUCKER_UPPER_RIGHT`

Значение `56` · Перечисление `BlendShapeEntry`

Верхняя правая часть губы выпячивается наружу.

<a id="entry-f9ca60204577ec"></a>

### `FT_LIP_PUCKER_UPPER_LEFT`

Значение `57` · Перечисление `BlendShapeEntry`

Верхняя левая часть губы выпячивается наружу.

<a id="entry-7c2a06e4cdd63f"></a>

### `FT_LIP_PUCKER_LOWER_RIGHT`

Значение `58` · Перечисление `BlendShapeEntry`

Нижняя правая часть губы выпячивается наружу.

<a id="entry-58d94aa3477ee8"></a>

### `FT_LIP_PUCKER_LOWER_LEFT`

Значение `59` · Перечисление `BlendShapeEntry`

Нижняя левая часть губы выпячивается наружу.

<a id="entry-c944c57858046f"></a>

### `FT_MOUTH_UPPER_UP_RIGHT`

Значение `60` · Перечисление `BlendShapeEntry`

Верхняя правая часть губы подтянута вверх.

<a id="entry-e884620badb9b0"></a>

### `FT_MOUTH_UPPER_UP_LEFT`

Значение `61` · Перечисление `BlendShapeEntry`

Верхняя левая часть губы подтянута вверх.

<a id="entry-ea3567b9567b49"></a>

### `FT_MOUTH_LOWER_DOWN_RIGHT`

Значение `62` · Перечисление `BlendShapeEntry`

Нижняя правая часть губы подтянута вверх.

<a id="entry-86fb48d3a174d3"></a>

### `FT_MOUTH_LOWER_DOWN_LEFT`

Значение `63` · Перечисление `BlendShapeEntry`

Нижняя левая часть губы подтянута вверх.

<a id="entry-c6f305b277ec7a"></a>

### `FT_MOUTH_UPPER_DEEPEN_RIGHT`

Значение `64` · Перечисление `BlendShapeEntry`

Верхняя правая часть губы вдавливается в щеку.

<a id="entry-7ccad47fb822aa"></a>

### `FT_MOUTH_UPPER_DEEPEN_LEFT`

Значение `65` · Перечисление `BlendShapeEntry`

Верхняя левая часть губы вдавливается в щеку.

<a id="entry-277a92c6cd7239"></a>

### `FT_MOUTH_UPPER_RIGHT`

Значение `66` · Перечисление `BlendShapeEntry`

Двигает верхнюю губу вправо.

<a id="entry-e2e844d7feaad9"></a>

### `FT_MOUTH_UPPER_LEFT`

Значение `67` · Перечисление `BlendShapeEntry`

Двигает верхнюю губу влево.

<a id="entry-e3f9a09a4403db"></a>

### `FT_MOUTH_LOWER_RIGHT`

Значение `68` · Перечисление `BlendShapeEntry`

Двигает нижнюю губу вправо.

<a id="entry-c9dacc19d4ff97"></a>

### `FT_MOUTH_LOWER_LEFT`

Значение `69` · Перечисление `BlendShapeEntry`

Двигает нижнюю губу влево.

<a id="entry-d8e88cedf72b48"></a>

### `FT_MOUTH_CORNER_PULL_RIGHT`

Значение `70` · Перечисление `BlendShapeEntry`

Уголок правой губы оттягивается по диагонали вверх и наружу.

<a id="entry-dc4ffabde64a01"></a>

### `FT_MOUTH_CORNER_PULL_LEFT`

Значение `71` · Перечисление `BlendShapeEntry`

Уголок левой губы оттягивается по диагонали вверх и наружу.

<a id="entry-94d81fee64f4d6"></a>

### `FT_MOUTH_CORNER_SLANT_RIGHT`

Значение `72` · Перечисление `BlendShapeEntry`

Правый уголок губы приподнят.

<a id="entry-3deb96f9c4d0cc"></a>

### `FT_MOUTH_CORNER_SLANT_LEFT`

Значение `73` · Перечисление `BlendShapeEntry`

Левый уголок губы приподнят.

<a id="entry-9e1395547b14d0"></a>

### `FT_MOUTH_FROWN_RIGHT`

Значение `74` · Перечисление `BlendShapeEntry`

Правый уголок губы оттягивается вниз.

<a id="entry-ff3e4c135d8cd3"></a>

### `FT_MOUTH_FROWN_LEFT`

Значение `75` · Перечисление `BlendShapeEntry`

Левый уголок губы оттягивается вниз.

<a id="entry-06589331dba753"></a>

### `FT_MOUTH_STRETCH_RIGHT`

Значение `76` · Перечисление `BlendShapeEntry`

Уголок рта оттягивается вперед и вниз.

<a id="entry-47848852ee57fd"></a>

### `FT_MOUTH_STRETCH_LEFT`

Значение `77` · Перечисление `BlendShapeEntry`

Уголок рта оттягивается вперед и вниз.

<a id="entry-0a6774def2eb4b"></a>

### `FT_MOUTH_DIMPLE_RIGHT`

Значение `78` · Перечисление `BlendShapeEntry`

Правый уголок губы оттянут назад.

<a id="entry-f9c9aabc8688af"></a>

### `FT_MOUTH_DIMPLE_LEFT`

Значение `79` · Перечисление `BlendShapeEntry`

Левый уголок губы оттянут назад.

<a id="entry-0a3267ae66a2c6"></a>

### `FT_MOUTH_RAISER_UPPER`

Значение `80` · Перечисление `BlendShapeEntry`

Поднимает и слегка выдвигает верхнюю часть рта.

<a id="entry-1a19c44e2e19c4"></a>

### `FT_MOUTH_RAISER_LOWER`

Значение `81` · Перечисление `BlendShapeEntry`

Поднимает и слегка выдвигает нижнюю часть рта.

<a id="entry-ca8cc21df1117a"></a>

### `FT_MOUTH_PRESS_RIGHT`

Значение `82` · Перечисление `BlendShapeEntry`

Правые губы сожмите и сведите вместе по вертикали.

<a id="entry-354167baff70b0"></a>

### `FT_MOUTH_PRESS_LEFT`

Значение `83` · Перечисление `BlendShapeEntry`

Губы левой стороны сожмите и сведите вместе по вертикали.

<a id="entry-c82e165fa3f936"></a>

### `FT_MOUTH_TIGHTENER_RIGHT`

Значение `84` · Перечисление `BlendShapeEntry`

Правые губы сжаты горизонтально.

<a id="entry-9fea57c1f40ef7"></a>

### `FT_MOUTH_TIGHTENER_LEFT`

Значение `85` · Перечисление `BlendShapeEntry`

Губы левой стороны сжаты горизонтально.

<a id="entry-97a888ec751270"></a>

### `FT_TONGUE_OUT`

Значение `86` · Перечисление `BlendShapeEntry`

Язык заметно высовывается изо рта.

<a id="entry-e18ccd93f0dc6d"></a>

### `FT_TONGUE_UP`

Значение `87` · Перечисление `BlendShapeEntry`

Язык направлен вверх.

<a id="entry-5c5ec3bde90c45"></a>

### `FT_TONGUE_DOWN`

Значение `88` · Перечисление `BlendShapeEntry`

Язык направлен вниз.

<a id="entry-ceb88775f661d7"></a>

### `FT_TONGUE_RIGHT`

Значение `89` · Перечисление `BlendShapeEntry`

Язык направлен вправо.

<a id="entry-a023106b4c6b01"></a>

### `FT_TONGUE_LEFT`

Значение `90` · Перечисление `BlendShapeEntry`

Кончики языка слева.

<a id="entry-cdc4ce9117c407"></a>

### `FT_TONGUE_ROLL`

Значение `91` · Перечисление `BlendShapeEntry`

Бока языка выгибаются, образуя рулет.

<a id="entry-35676c93ab6f6d"></a>

### `FT_TONGUE_BLEND_DOWN`

Значение `92` · Перечисление `BlendShapeEntry`

Язык выгибается вверх, а затем вниз во рту.

<a id="entry-6b6402ee3c0287"></a>

### `FT_TONGUE_CURL_UP`

Значение `93` · Перечисление `BlendShapeEntry`

Язык выгибается вниз, а затем вверх во рту.

<a id="entry-79fad3b6f0a483"></a>

### `FT_TONGUE_SQUISH`

Значение `94` · Перечисление `BlendShapeEntry`

Язык сжимается и утолщается.

<a id="entry-6d280fe12dc3dc"></a>

### `FT_TONGUE_FLAT`

Значение `95` · Перечисление `BlendShapeEntry`

Язык становится плоским и истонченным.

<a id="entry-ec4a3cc89fff9e"></a>

### `FT_TONGUE_TWIST_RIGHT`

Значение `96` · Перечисление `BlendShapeEntry`

Кончик языка вращается по часовой стрелке, а остальная часть языка постепенно следует за ним.

<a id="entry-b25582dc01bebb"></a>

### `FT_TONGUE_TWIST_LEFT`

Значение `97` · Перечисление `BlendShapeEntry`

Кончик языка вращается против часовой стрелки, а остальная часть языка постепенно следует за ним.

<a id="entry-3681b38334d856"></a>

### `FT_SOFT_PALATE_CLOSE`

Значение `98` · Перечисление `BlendShapeEntry`

Внутренняя часть рта закрывается.

<a id="entry-f7690710668e1c"></a>

### `FT_THROAT_SWALLOW`

Значение `99` · Перечисление `BlendShapeEntry`

Кадык заметно проглатывается.

<a id="entry-9316242b810e7e"></a>

### `FT_NECK_FLEX_RIGHT`

Значение `100` · Перечисление `BlendShapeEntry`

Правая сторона шеи заметно сгибается.

<a id="entry-e77b322e41865f"></a>

### `FT_NECK_FLEX_LEFT`

Значение `101` · Перечисление `BlendShapeEntry`

Левая сторона шеи заметно изгибается.

<a id="entry-ec7ae882c84350"></a>

### `FT_EYE_CLOSED`

Значение `102` · Перечисление `BlendShapeEntry`

Закрывает оба века.

<a id="entry-1368655781ceb4"></a>

### `FT_EYE_WIDE`

Значение `103` · Перечисление `BlendShapeEntry`

Расширяет оба века.

<a id="entry-75ce96fdee4ce1"></a>

### `FT_EYE_SQUINT`

Значение `104` · Перечисление `BlendShapeEntry`

Щурит оба века.

<a id="entry-cc30bdd5c2722d"></a>

### `FT_EYE_DILATION`

Значение `105` · Перечисление `BlendShapeEntry`

Расширяет оба зрачка.

<a id="entry-05cfee44442d27"></a>

### `FT_EYE_CONSTRICT`

Значение `106` · Перечисление `BlendShapeEntry`

Сужает оба зрачка.

<a id="entry-d84db61edc486c"></a>

### `FT_BROW_DOWN_RIGHT`

Значение `107` · Перечисление `BlendShapeEntry`

Тянет правую бровь вниз и внутрь.

<a id="entry-a495f45abaa6c3"></a>

### `FT_BROW_DOWN_LEFT`

Значение `108` · Перечисление `BlendShapeEntry`

Тянет левую бровь вниз и внутрь.

<a id="entry-fc249d2947741b"></a>

### `FT_BROW_DOWN`

Значение `109` · Перечисление `BlendShapeEntry`

Тянет обе брови вниз и внутрь.

<a id="entry-0888f9604829c3"></a>

### `FT_BROW_UP_RIGHT`

Значение `110` · Перечисление `BlendShapeEntry`

Правая бровь выглядит обеспокоенной.

<a id="entry-32bf6d12d63091"></a>

### `FT_BROW_UP_LEFT`

Значение `111` · Перечисление `BlendShapeEntry`

Левая бровь выглядит обеспокоенной.

<a id="entry-915a4cafa66684"></a>

### `FT_BROW_UP`

Значение `112` · Перечисление `BlendShapeEntry`

Обе брови выглядят обеспокоенными.

<a id="entry-52183759b485ee"></a>

### `FT_NOSE_SNEER`

Значение `113` · Перечисление `BlendShapeEntry`

Все лицо усмехается.

<a id="entry-6b73853e6463d3"></a>

### `FT_NASAL_DILATION`

Значение `114` · Перечисление `BlendShapeEntry`

Оба носовых канала расширяются.

<a id="entry-6e72f0f72bded8"></a>

### `FT_NASAL_CONSTRICT`

Значение `115` · Перечисление `BlendShapeEntry`

Оба носовых канала сужаются.

<a id="entry-01be92d172cc82"></a>

### `FT_CHEEK_PUFF`

Значение `116` · Перечисление `BlendShapeEntry`

Надувает обе щеки.

<a id="entry-b5aa8b6f07945a"></a>

### `FT_CHEEK_SUCK`

Значение `117` · Перечисление `BlendShapeEntry`

Сосет обе щеки.

<a id="entry-5936335a387947"></a>

### `FT_CHEEK_SQUINT`

Значение `118` · Перечисление `BlendShapeEntry`

Поднимает обе щеки.

<a id="entry-ca2dcd6d823c46"></a>

### `FT_LIP_SUCK_UPPER`

Значение `119` · Перечисление `BlendShapeEntry`

Подтягивает верхнюю губу.

<a id="entry-9853cedc088a0a"></a>

### `FT_LIP_SUCK_LOWER`

Значение `120` · Перечисление `BlendShapeEntry`

Подтягивает нижнюю губу.

<a id="entry-62d3ec814e1dca"></a>

### `FT_LIP_SUCK`

Значение `121` · Перечисление `BlendShapeEntry`

Поджимает обе губы.

<a id="entry-e2c62556a77051"></a>

### `FT_LIP_FUNNEL_UPPER`

Значение `122` · Перечисление `BlendShapeEntry`

Воронки в верхней губе.

<a id="entry-183c7d5309b06e"></a>

### `FT_LIP_FUNNEL_LOWER`

Значение `123` · Перечисление `BlendShapeEntry`

Воронки на нижней губе.

<a id="entry-d672586a3abfa7"></a>

### `FT_LIP_FUNNEL`

Значение `124` · Перечисление `BlendShapeEntry`

Воронки на обеих губах.

<a id="entry-f0e7bbbfed3146"></a>

### `FT_LIP_PUCKER_UPPER`

Значение `125` · Перечисление `BlendShapeEntry`

Верхняя часть губы выпячивается наружу.

<a id="entry-42b4160e8d6e5b"></a>

### `FT_LIP_PUCKER_LOWER`

Значение `126` · Перечисление `BlendShapeEntry`

Нижняя часть губы выпячивается наружу.

<a id="entry-b4c3f208561ef6"></a>

### `FT_LIP_PUCKER`

Значение `127` · Перечисление `BlendShapeEntry`

Губы выпячиваются наружу.

<a id="entry-8d1a907ecfd0bf"></a>

### `FT_MOUTH_UPPER_UP`

Значение `128` · Перечисление `BlendShapeEntry`

Поднимает верхнюю губу.

<a id="entry-24a7d8e34ab853"></a>

### `FT_MOUTH_LOWER_DOWN`

Значение `129` · Перечисление `BlendShapeEntry`

Опускает нижнюю губу.

<a id="entry-0f21c9dd9b70ab"></a>

### `FT_MOUTH_OPEN`

Значение `130` · Перечисление `BlendShapeEntry`

Рот открывается, обнажая зубы.

<a id="entry-9f61a178c94d71"></a>

### `FT_MOUTH_RIGHT`

Значение `131` · Перечисление `BlendShapeEntry`

Двигает ртом вправо.

<a id="entry-dca3ece7f1dd8f"></a>

### `FT_MOUTH_LEFT`

Значение `132` · Перечисление `BlendShapeEntry`

Двигает ртом влево.

<a id="entry-22d61a36e27e17"></a>

### `FT_MOUTH_SMILE_RIGHT`

Значение `133` · Перечисление `BlendShapeEntry`

Улыбка правой стороной рта.

<a id="entry-01b938a5ba5f75"></a>

### `FT_MOUTH_SMILE_LEFT`

Значение `134` · Перечисление `BlendShapeEntry`

Улыбка левой стороной рта.

<a id="entry-a021223bf1452e"></a>

### `FT_MOUTH_SMILE`

Значение `135` · Перечисление `BlendShapeEntry`

Рот выражает улыбку.

<a id="entry-c6a9a42b23a16d"></a>

### `FT_MOUTH_SAD_RIGHT`

Значение `136` · Перечисление `BlendShapeEntry`

Правая сторона рта выражает грусть.

<a id="entry-8810b5a373b038"></a>

### `FT_MOUTH_SAD_LEFT`

Значение `137` · Перечисление `BlendShapeEntry`

Левая сторона рта выражает грусть.

<a id="entry-c8a70b82d0c37a"></a>

### `FT_MOUTH_SAD`

Значение `138` · Перечисление `BlendShapeEntry`

Рот выражает грусть.

<a id="entry-622b26576ebb67"></a>

### `FT_MOUTH_STRETCH`

Значение `139` · Перечисление `BlendShapeEntry`

Рот растягивается.

<a id="entry-e225ca4ee497cd"></a>

### `FT_MOUTH_DIMPLE`

Значение `140` · Перечисление `BlendShapeEntry`

Ямочки в уголках губ.

<a id="entry-f10af6b1602c6e"></a>

### `FT_MOUTH_TIGHTENER`

Значение `141` · Перечисление `BlendShapeEntry`

Рот напрягается.

<a id="entry-e3cf9632b4dd7f"></a>

### `FT_MOUTH_PRESS`

Значение `142` · Перечисление `BlendShapeEntry`

Губы сжаты.

<a id="entry-4f02a01078e841"></a>

### `FT_MAX`

Значение `143` · Перечисление `BlendShapeEntry`

Представляет размер перечисления `BlendShapeEntry`.

## Дополнительные методы в дампе Windows

<a id="entry-9833f620f3c163"></a>

### `get_blend_shapes() → PackedFloat32Array`

[xr_face_tracker.cpp, строка 212](../source/servers/eb66ae5d2015bd.html#f4)

Возвращает значение свойства `blend_shapes`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-d58de631705726"></a>

### `set_blend_shapes(weights: PackedFloat32Array) → void`

[xr_face_tracker.cpp, строка 222](../source/servers/eb66ae5d2015bd.html#f5)

Записывает значение свойства `blend_shapes`. Ограничения и смысл значения приведены в описании свойства выше.

## Реализация в исходниках

- [servers/xr/xr_face_tracker.cpp](../source/servers/eb66ae5d2015bd.html)
