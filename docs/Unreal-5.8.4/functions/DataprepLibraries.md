# DataprepLibraries

[Все модули](README.md)

## `` DataprepFilterLibrary:FilterByClass ``

Фильтровать массив на основе класса объекта.
@param       TargetArray             Массив объекта для фильтрации. Массив не изменится.
@param       ObjectClass             Класс объекта.
@return      Отфильтрованный список.

`` /Script/DataprepLibraries.DataprepFilterLibrary:FilterByClass ``

## `` DataprepFilterLibrary:FilterByName ``

Фильтровать массив на основе названия объекта.
@param       TargetArray             Массив объекта для фильтрации. Массив не изменится.
@param       NameSubString   Название для фильтрации.
@param       StringMatch             Содержит NameSubString, ИЛИ совпадает с подстановочными символами *?, ИЛИ имеет в точности то же самое значение.
@return      Возвращает отфильтрованный список.

`` /Script/DataprepLibraries.DataprepFilterLibrary:FilterByName ``

## `` DataprepFilterLibrary:FilterBySize ``

Фильтровать массив на основе размера геометрии.
@param       TargetArray             Массив акторов или StaticMeshes для фильтрации. Массив не изменится.
@param   SizeSource        Размер ссылки
@param   FilterMode        Как сравнивать размер объекта с пороговым значением
@param   Threshold         Предельное значение
@return      Возвращает отфильтрованный список.

`` /Script/DataprepLibraries.DataprepFilterLibrary:FilterBySize ``

## `` DataprepFilterLibrary:FilterByTag ``

Фильтровать массив на основе тега.
@param       TargetArray             Массив акторов для фильтрации. Массив не изменится.
@param       Tag                     Тег для фильтрации.
@return      Возвращает отфильтрованный список.

`` /Script/DataprepLibraries.DataprepFilterLibrary:FilterByTag ``

## `` DataprepOperationsLibrary:AddMetadata ``

Добавляет метаданные к выбранным объектам, которые реализуют интерфейс UInterface_AssetUserData.
@param SelectedObjects:      Учитываемые объекты
@param InMetadata:           Добавляемые метаданные

`` /Script/DataprepLibraries.DataprepOperationsLibrary:AddMetadata ``

## `` DataprepOperationsLibrary:AddTags ``

Добавляет теги для набора акторов
@param SelectedObjects       Объекты, в которые добавляются теги
@param Tags                          Массив добавляемых тегов

`` /Script/DataprepLibraries.DataprepOperationsLibrary:AddTags ``

## `` DataprepOperationsLibrary:AddToLayer ``

Добавить всех акторов в заданный слой.
@param SelectedObjects:      Учитываемые объекты
@param LayerName:    Имя подпапки
@note Эта операция распространяется только на ресурсы

`` /Script/DataprepLibraries.DataprepOperationsLibrary:AddToLayer ``

## `` DataprepOperationsLibrary:ConsolidateObjects ``

Заменить все ссылки на ресурсы в массиве, кроме первой, на первый ресурс массива.
@param SelectedObjects       Объединяемые объекты

`` /Script/DataprepLibraries.DataprepOperationsLibrary:ConsolidateObjects ``

## `` DataprepOperationsLibrary:FlipFaces ``

Перевернуть поверхности всех элементов набора статичных сеток или акторов статичных сеток
@param SelectedObjects       Объекты, для которых выполняется переворот поверхностей

`` /Script/DataprepLibraries.DataprepOperationsLibrary:FlipFaces ``

## `` DataprepOperationsLibrary:RandomizeTransform ``

Изменяет преобразование выбранных объектов, применяя случайное смещение к одному из компонентов преобразования (вращение, масштаб или перенос)
@param SelectedObjects:      Объекты для преобразования
@param TransformType:       Выбранный компонент преобразования для случайного изменения
@param Min:                          Начало диапазона случайного выбора
@param Max:                          Конец диапазона случайного выбора

`` /Script/DataprepLibraries.DataprepOperationsLibrary:RandomizeTransform ``

## `` DataprepOperationsLibrary:ResizeTextures ``

Изменить размер текстур до максимальной ширины/высоты и опционально обеспечить размер в степени числа два.
@param InTextures:   Текстуры, размер которых изменяется
@param InMaxSize:    Макс. допустимая ширина или высота.
@note — Эта операция применяется только к ресурсам

`` /Script/DataprepLibraries.DataprepOperationsLibrary:ResizeTextures ``

## `` DataprepOperationsLibrary:SetCollisionComplexity ``

Установить сложность коллизии для выбранных сеток
@param       InSelectedObjects                       Массив сеток для обработки.
@param       InCollisionTraceFlag            Сложность новой коллизии.
@param       InModifiedObjects                       Список изменённых сеток.

`` /Script/DataprepLibraries.DataprepOperationsLibrary:SetCollisionComplexity ``

## `` DataprepOperationsLibrary:SetConvexDecompositionCollision ``

Добавить сложную коллизию к статичным сеткам, содержащимся во входном массиве,
с помощью акторов из этого же массива
@param       SelectedActors                  Массив акторов для обработки.
@param       HullCount                               Максимальное количество частей сложной формы, которые будут созданы. Должно быть положительным.
@param       MaxHullVerts                    Максимальное количество вершин, разрешённое для любой созданной оболочки сложной формы.
@param       HullPrecision                   Количество вокселей, используемых при создании коллизии. Должно быть положительным.
@remark: Статичные сетки не перестраиваются после установки новых настроек коллизий
Генерирует массив уникальных статичных сеток на основе входного массива либо путём приведения типа,
если объект UObject является UStaticMesh, либо путём сбора статичных сеток, на которые имеются ссылки, если объект UObject
является AActor
Вызывает UEditorStaticMeshLibrary::SetConvexDecompositionCollisions для каждой статичной сетки в полученном массиве.
Обратите внимание, что все простые коллизии на каждой статичной сетке в полученном массиве будут удалены.

`` /Script/DataprepLibraries.DataprepOperationsLibrary:SetConvexDecompositionCollision ``

## `` DataprepOperationsLibrary:SetLODGroup ``

Удалить содержимое ввода
@param Objects Удаляемые объекты
@remark: Статичные сетки не перестраиваются после установки новых групп уровня детализации

`` /Script/DataprepLibraries.DataprepOperationsLibrary:SetLODGroup ``

## `` DataprepOperationsLibrary:SetLods ``

Сгенерировать уровни детализации для статичных сеток, содержащихся во входном массиве,
с помощью акторов из этого же массива
@param       SelectedObjects                 Массив UObjects для обработки.
@param       ReductionOptions                Параметры генерации уровней детализации для сетки.
@remark: Статичные сетки не перестраиваются после установки новых уровней детализации
Генерирует массив уникальных статичных сеток на основе входного массива либо путём приведения типа,
если объект UObject является UStaticMesh, либо путём сбора статичных сеток, на которые имеются ссылки, если объект UObject
является AActor
Вызывает UEditorStaticMeshLibrary::SetLods для каждой статичной сетки в полученном массиве.

`` /Script/DataprepLibraries.DataprepOperationsLibrary:SetLods ``

## `` DataprepOperationsLibrary:SetMaterial ``

Установить материал для всех элементов набора статичных сеток или акторов статичных сеток
@param SelectedObjects       Объекты, для которых устанавливается материал ввода
@param MaterialInterface Используемый материал

`` /Script/DataprepLibraries.DataprepOperationsLibrary:SetMaterial ``

## `` DataprepOperationsLibrary:SetMesh ``

Установить сетку для всех элементов набора акторов, содержащих StaticMeshComponents
@param SelectedObjects       Объекты для установки входной сетки
@param MeshSubstitute        Используемая сетка

`` /Script/DataprepLibraries.DataprepOperationsLibrary:SetMesh ``

## `` DataprepOperationsLibrary:SetMobility ``

Установить подвижность для набора акторов статичной сетки
@param SelectedObjects Объекты, для которых устанавливается подвижность
@param MobilityType Тип мобильности, устанавливаемый для выбранных акторов сетки
@remark: Будут приниматься во внимание только объекты класса AStaticMeshActor

`` /Script/DataprepLibraries.DataprepOperationsLibrary:SetMobility ``

## `` DataprepOperationsLibrary:SetNaniteSettings ``

Задать настройки Nanite для выбранных сеток
@param       InSelectedObjects                       Массив объектов для обработки.
@param       bInEnabled                                      Если true, будут сгенерированы данные Nanite.
@param       InPositionPrecision                     Размер шага: 2^(-PositionPrecision) см. MIN_int32 — автоматически.
@param       InPercentTriangles                      Процент сохраняемых треугольников из уровня детализации 0. 1,0 = без уменьшения, 0,0 = без треугольников.
@param       OutModifiedObjects                      Список изменённых объектов, к которым будут добавлены обработанные сетки

`` /Script/DataprepLibraries.DataprepOperationsLibrary:SetNaniteSettings ``

## `` DataprepOperationsLibrary:SetSimpleCollision ``

Установить одну простую коллизию с заданным типом формы на статичных сетках, содержащихся
во входном массиве или на которые ссылаются акторы, содержащиеся во входном массиве.
@param       SelectedActors                  Массив акторов для обработки.
@param       ShapeType                               Параметры добавления простой коллизии к сетке.
@remark: Статичные сетки не перестраиваются после установки новых настроек коллизий
Генерирует массив уникальных статичных сеток на основе входного массива либо путём приведения,
если объект UObject является UStaticMesh, либо путём сбора статичных сеток, на которые имеются ссылки, если объект UObject
является AActor
Вызывает UEditorStaticMeshLibrary::RemoveCollisions для удаления всех существующих коллизий
на каждой статичной сетке результирующего массива
Вызывает UEditorStaticMeshLibrary::AddSimpleCollisions для каждой статичной сетки из результирующего массива.

`` /Script/DataprepLibraries.DataprepOperationsLibrary:SetSimpleCollision ``

## `` DataprepOperationsLibrary:SetSubOuputFolder ``

Добавить или редактировать UDataprepConsumerUserData с запрошенным названием для подпапки
@param SelectedObjects:      Учитываемые объекты
@param SubFolderName:        Название подпапки
@note — Эта операция применима только к ресурсам

`` /Script/DataprepLibraries.DataprepOperationsLibrary:SetSubOuputFolder ``

## `` DataprepOperationsLibrary:SetSubOuputLevel ``

Добавить/редактировать UDataprepConsumerUserData с запрошенным названием для подуровня.
@param SelectedObjects:      Рассматриваемые объекты.
@param SubLevelName:        Имя подуровна.
@note Эта операция применима только к акторам

`` /Script/DataprepLibraries.DataprepOperationsLibrary:SetSubOuputLevel ``

## `` DataprepOperationsLibrary:SubstituteMaterial ``

Заменяет указанные материалы во всех или определённых папках с контентом на заданные материалы
@param SelectedObjects: объекты, которые должны быть заменены
@param MaterialSearch: название искомого материала(-ов). Поддерживаются подстановочные символы
@param StringMatch: тип сопоставления со строкой MaterialSearch
@param MaterialSubstitute: материал, используемый для замены
@remark: переопределение материала добавляется к компонентам статичной сетки, если искомый материал использует прикреплённая к ним статичная сетка,
                     а не они сами

`` /Script/DataprepLibraries.DataprepOperationsLibrary:SubstituteMaterial ``

## `` DataprepOperationsLibrary:SubstituteMaterialsByTable ``

Заменяет указанные материалы на запрошенные во всех или определённых папках с контентом
@param SelectedObjects: Объекты для замены
@param DataTable: таблица данных для замены
@remark: SubstituteMaterial вызывается для каждой записи таблицы входных данных

`` /Script/DataprepLibraries.DataprepOperationsLibrary:SubstituteMaterialsByTable ``

## `` DataprepOperationsLibrary:SubstituteMesh ``

Заменяет указанные сетки во всех или определённых папках с контентом на заданные сетки
@param SelectedObjects: объекты, которые должны быть заменены
@param MaterialSearch: название искомой сетки(-ок). Поддерживаются подстановочные символы
@param StringMatch:          тип сопоставления со строкой MeshSearch
@param MeshSubstitute:       сетка, используемая для замены

`` /Script/DataprepLibraries.DataprepOperationsLibrary:SubstituteMesh ``

## `` DataprepOperationsLibrary:SubstituteMeshesByTable ``

Заменяет указанные сетки на запрошенные во всех или определённых папках с контентом
@param SelectedObjects:      Объекты для замены
@param DataTable:            таблица данных для замены
@remark: SubstituteMesh вызывается для каждой записи таблицы входных данных

`` /Script/DataprepLibraries.DataprepOperationsLibrary:SubstituteMeshesByTable ``

