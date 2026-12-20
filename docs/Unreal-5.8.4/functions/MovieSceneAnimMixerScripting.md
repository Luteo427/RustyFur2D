# MovieSceneAnimMixerScripting

[Все модули](README.md)

## `` MovieSceneAnimMixerLayerExtensions:GetDisplayName ``

Получить отображаемое название для этого слоя

`` /Script/MovieSceneAnimMixerScripting.MovieSceneAnimMixerLayerExtensions:GetDisplayName ``

## `` MovieSceneAnimMixerLayerExtensions:GetLayerIndex ``

Получить индекс этого слоя в его родительской дорожке микшера

`` /Script/MovieSceneAnimMixerScripting.MovieSceneAnimMixerLayerExtensions:GetLayerIndex ``

## `` MovieSceneAnimMixerLayerExtensions:GetSections ``

Получить все секции на этом слое

`` /Script/MovieSceneAnimMixerScripting.MovieSceneAnimMixerLayerExtensions:GetSections ``

## `` MovieSceneAnimMixerLayerExtensions:IsEmpty ``

Проверить, что этот слой пуст (нет секций и нет дочерней дорожки)

`` /Script/MovieSceneAnimMixerScripting.MovieSceneAnimMixerLayerExtensions:IsEmpty ``

## `` MovieSceneAnimMixerLayerExtensions:SetDisplayName ``

Необязательное отображаемое название для этого слоя

`` /Script/MovieSceneAnimMixerScripting.MovieSceneAnimMixerLayerExtensions:SetDisplayName ``

## `` MovieSceneAnimMixerTrackExtensions:AddAnimation ``

Добавить скелетную анимацию к определённому слою в указанном начальном кадре

`` /Script/MovieSceneAnimMixerScripting.MovieSceneAnimMixerTrackExtensions:AddAnimation ``

## `` MovieSceneAnimMixerTrackExtensions:AddChildTrackToLayer ``

Добавить дочернюю дорожку (например, Регулятор каркаса) к определённому слою.
Это операция в интерфейсе для добавления типа дорожки к пустому слою микшера.
Дорожка займёт весь слой (слои поддерживают либо секции, либо дочернюю дорожку, но не оба варианта).

`` /Script/MovieSceneAnimMixerScripting.MovieSceneAnimMixerTrackExtensions:AddChildTrackToLayer ``

## `` MovieSceneAnimMixerTrackExtensions:AddLayer ``

Добавить новый пустой слой в конце

`` /Script/MovieSceneAnimMixerScripting.MovieSceneAnimMixerTrackExtensions:AddLayer ``

## `` MovieSceneAnimMixerTrackExtensions:GetLayerCount ``

Получить количество слоёв на этой дорожке микшера

`` /Script/MovieSceneAnimMixerScripting.MovieSceneAnimMixerTrackExtensions:GetLayerCount ``

## `` MovieSceneAnimMixerTrackExtensions:GetLayers ``

Получить все слои на этой дорожке микшера

`` /Script/MovieSceneAnimMixerScripting.MovieSceneAnimMixerTrackExtensions:GetLayers ``

## `` MovieSceneAnimMixerTrackExtensions:GetTransitionBetween ``

Получить переход между двумя конкретными секциями или nullptr, если такового не существует

`` /Script/MovieSceneAnimMixerScripting.MovieSceneAnimMixerTrackExtensions:GetTransitionBetween ``

## `` MovieSceneAnimMixerTrackExtensions:GetTransitionsForSection ``

Получить все секции перехода, которые ссылаются на заданную секцию как на «исходную» или «конечную»

`` /Script/MovieSceneAnimMixerScripting.MovieSceneAnimMixerTrackExtensions:GetTransitionsForSection ``

## `` MovieSceneAnimMixerTrackExtensions:InsertLayer ``

Вставить новый пустой слой по указанному индексу, сдвигая существующие слои вниз

`` /Script/MovieSceneAnimMixerScripting.MovieSceneAnimMixerTrackExtensions:InsertLayer ``

## `` MovieSceneAnimMixerTransitionExtensions:ChangeTransitionType ``

Заменить этот переход новым переходом указанного класса, по возможности сохраняя данные смешивания.
Возвращает новый переход или nullptr в случае неудачи.

`` /Script/MovieSceneAnimMixerScripting.MovieSceneAnimMixerTransitionExtensions:ChangeTransitionType ``

## `` MovieSceneAnimMixerTransitionExtensions:GetFromSection ``

Получить секцию, из которой выполняется смешивание этого перехода

`` /Script/MovieSceneAnimMixerScripting.MovieSceneAnimMixerTransitionExtensions:GetFromSection ``

## `` MovieSceneAnimMixerTransitionExtensions:GetToSection ``

Получить секцию, в которую выполняется смешивание этого перехода

`` /Script/MovieSceneAnimMixerScripting.MovieSceneAnimMixerTransitionExtensions:GetToSection ``

## `` MovieSceneAnimMixerTransitionExtensions:GetTransitionDisplayName ``

Получить отображаемое название для этого типа перехода

`` /Script/MovieSceneAnimMixerScripting.MovieSceneAnimMixerTransitionExtensions:GetTransitionDisplayName ``

## `` MovieSceneAnimMixerTransitionExtensions:IsTransitionValid ``

Проверить, является ли этот переход структурно допустимым (обе секции существуют, находятся в одной строке и перекрываются)

`` /Script/MovieSceneAnimMixerScripting.MovieSceneAnimMixerTransitionExtensions:IsTransitionValid ``

## `` MovieSceneDecorationContainerExtensions:AddDecoration ``

Добавить декорацию по классу. Возвращает декорацию (существующую или только что созданную).

`` /Script/MovieSceneAnimMixerScripting.MovieSceneDecorationContainerExtensions:AddDecoration ``

## `` MovieSceneDecorationContainerExtensions:FindDecoration ``

Найти декоративный элемент определённого класса в этом контейнере или nullptr, если он отсутствует

`` /Script/MovieSceneAnimMixerScripting.MovieSceneDecorationContainerExtensions:FindDecoration ``

## `` MovieSceneDecorationContainerExtensions:GetCompatibleDecorations ``

Получить все классы декоративных элементов, которые можно добавить в этот контейнер

`` /Script/MovieSceneAnimMixerScripting.MovieSceneDecorationContainerExtensions:GetCompatibleDecorations ``

## `` MovieSceneDecorationContainerExtensions:GetDecorations ``

Получить все декоративные элементы, которые сейчас находятся в этом контейнере

`` /Script/MovieSceneAnimMixerScripting.MovieSceneDecorationContainerExtensions:GetDecorations ``

## `` MovieSceneDecorationContainerExtensions:RemoveDecoration ``

Удалить декорацию по классу

`` /Script/MovieSceneAnimMixerScripting.MovieSceneDecorationContainerExtensions:RemoveDecoration ``

