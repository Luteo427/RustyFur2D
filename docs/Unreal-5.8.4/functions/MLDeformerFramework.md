# MLDeformerFramework

[Все модули](README.md)

## `` MLDeformerComponent:FindSkeletalMeshComponent ``

Найти компонент скелетной сетки, к которому нужно применить деформатор.
Будет возвращён компонент скелетной сетки (в этом акторе), использующий ту же скелетную сетку, на которой происходило обучение ресурса, переданного в ML Deformer.
Если такого компонента скелетной сетки нет, возвращается nullptr.
@param Asset Ресурс ML Deformer для поиска компонента.
@return Наиболее подходящий компонент скелетной сетки.

`` /Script/MLDeformerFramework.MLDeformerComponent:FindSkeletalMeshComponent ``

## `` MLDeformerComponent:GetDeformerAsset ``

Получить ресурс ML Deformer, который используется этим компонентом.
@return Указатель на ресурс ML Deformer.

`` /Script/MLDeformerFramework.MLDeformerComponent:GetDeformerAsset ``

## `` MLDeformerComponent:GetModelInstance ``

Получить экземпляр модели ML Deformer, используемый этим компонентом в данный момент.
Экземпляр отвечает за логический вывод и ввод данных в нейросеть.
@return Указатель на объект экземпляра модели.

`` /Script/MLDeformerFramework.MLDeformerComponent:GetModelInstance ``

## `` MLDeformerComponent:GetSkeletalMeshComponent ``

Получить компонент скелетной сетки, с которым будет работать ML Deformer.
Этот компонент ML Deformer будет деформировать скелетную сетку, настроенную внутри компонента скелетной сетки.
@return Указатель на компонент скелетной сетки, сетка которого будет деформирована этим компонентом ML Deformer.

`` /Script/MLDeformerFramework.MLDeformerComponent:GetSkeletalMeshComponent ``

## `` MLDeformerComponent:GetWeight ``

Получить текущий вес ML Deformer. Значение 0 означает, что функция полностью отключена, а значение 1 — полностью активна.
Возможные значения находятся в диапазоне от 0 до 1.

`` /Script/MLDeformerFramework.MLDeformerComponent:GetWeight ``

## `` MLDeformerComponent:SetDeformerAsset ``

Установить ресурс деформатора, который используется этим компонентом.
Инициирует повторное создание внутреннего экземпляра ML Deformer.
@param InDeformerAsset Указатель на ресурс деформатора.

`` /Script/MLDeformerFramework.MLDeformerComponent:SetDeformerAsset ``

## `` MLDeformerComponent:SetWeight ``

Задать вес ML Deformer. Он определяет активность деформатора. Можно рассматривать как вес смешивания.
Значение 0 означает неактивность. В этом случае некоторые вычисления пропускаются.
Значение 1 означает, что он полностью активен.
Значения от 0 до 1 создают смешивание этих двух состояний.
Нужно вызывать после вызова SetupComponent.
@param NormalizedWeightValue Значение веса.

`` /Script/MLDeformerFramework.MLDeformerComponent:SetWeight ``

## `` MLDeformerComponent:UpdateSkeletalMeshComponent ``

Найти компонент скелетной сетки, с которым должен работать этот деформатор, и установить его в качестве целевого компонента.

`` /Script/MLDeformerFramework.MLDeformerComponent:UpdateSkeletalMeshComponent ``

## `` MLDeformerModel:GetVertexAttributeNames ``

Получить названия атрибутов всех вершин на скелетной сетке. Сюда входят только те, которые не генерируются движком автоматически.

`` /Script/MLDeformerFramework.MLDeformerModel:GetVertexAttributeNames ``

## `` MLDeformerMorphModel:SetMorphTargetDeltaFloats ``

Задать дельты для каждой вершины в виде набора чисел с плавающей запятой. На каждую вершину должно приходиться 3 числа с плавающей запятой.
Эти дельты используются для внутренней генерации сжатых целевых объектов морфинга. Обычно этот метод вызывается из
сценария обучения Python после генерации в нём дельт целевых объектов морфинга.
Объединить все дельты в один буфер следующим образом: [morphdeltas_target0, morphdeltas_target1, …, morphdeltas_targetN].
Порядок вершин должен быть следующим: [(x, y, z), (x, y, z), (x, y, z)].
Это то же самое, что и SetMorphTargetDeltas, но вместо векторов используется массив чисел с плавающей запятой.
@param Deltas Массив чисел с плавающей запятой, содержащий дельты. Количество элементов в массиве должно быть равно (NumMorphs * NumBaseMeshVerts * 3).

`` /Script/MLDeformerFramework.MLDeformerMorphModel:SetMorphTargetDeltaFloats ``

## `` MLDeformerMorphModel:SetMorphTargetDeltas ``

Установить дельты модели целевого объекта морфинга в виде массива трёхмерных векторов.
Эти дельты используются для внутренней генерации сжатых целевых объектов морфинга. Обычно этот метод вызывается из
сценария обучения Python после генерации в нём дельт целевых объектов морфинга.
Объединить все дельты в один буфер следующим образом: [morphdeltas_target0, morphdeltas_target1, …, morphdeltas_targetN].
Это то же самое, что и SetMorphTargetDeltaFloats, но вместо чисел с плавающей запятой используются векторы.
@param Deltas Массив трёхмерных векторов, содержащий дельты вершин. Количество элементов в массиве должно быть равно (NumMorphs * NumBaseMeshVerts).

`` /Script/MLDeformerFramework.MLDeformerMorphModel:SetMorphTargetDeltas ``

## `` MLDeformerMorphModel:SetMorphTargetsErrorOrder ``

Установить порядок важности при использовании уровней детализации для целевых объектов морфинга.
По сути, определяет порядок сортировки целевых объектов морфинга, основанный на ошибке, которую они вносят при их отключении.
@param MorphTargetOrder Массив индексов целевых объектов морфинга, начиная с самого важного целевого объекта морфинга и заканчивая индексом наименее важного целевого объекта морфинга.
@param ErrorValues Значение ошибки для каждого целевого объекта морфинга (без сортировки), где индекс 0 содержит значение ошибки первого целевого объекта морфинга, который не обязательно является объектом с наибольшей ошибкой.

`` /Script/MLDeformerFramework.MLDeformerMorphModel:SetMorphTargetsErrorOrder ``

## `` MLDeformerMorphModel:SetMorphTargetsMinMaxWeights ``

Установить минимальное и максимальное значения, которые были у целевых объектов морфинга во время обучения.
Можно ограничить выходные веса сети в этих диапазонах, чтобы убедиться, что выходное значение будет предсказуемым,
когда получены входные данные, которые выходят далеко за пределы диапазона, который наблюдался во время обучения.
Размер массива должен равняться количеству целевых объектов морфинга или быть пустым. Если размер пуст, ограничение будет игнорироваться, даже если оно включено.
@param MinValues Минимальные значения веса, по одному на каждый целевой объект морфинга.
@param MaxValues Максимальные значения веса, по одному на каждый целевой объект морфинга.

`` /Script/MLDeformerFramework.MLDeformerMorphModel:SetMorphTargetsMinMaxWeights ``

