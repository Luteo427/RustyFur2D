# MassAIBehavior

[Все модули](README.md)

## `` MassLookAtSubsystem:CreateLookAtActorRequest ``

Создаёт новый запрос LookAt с заданными параметрами для массовой сущности, связанной с \'ViewerActor\', если таковая имеется.
@param ViewerActor Актор, связанный с массовой сущностью, которая должна выполнять LookAt
@param Priority Приоритет, присвоенный запросу, который повлияет на выбранный запрос среди множества других запросов, направленных одной и той же сущности
@param TargetActor Актор, используемый как ссылка для целевого местоположения. Если актор имеет связанную с ним массовую сущность,
целевое местоположение будет обновляться во время жизни запроса. Иначе местоположение актора будет использоваться для создания LookAt с помощью статического целевого местоположения
@param InterpolationSpeed Необязательный параметр для использования заданной скорости интерполяции
@param CustomInterpolationSpeed Необязательный параметр для указания настраиваемой скорости интерполяции, когда для \'InterpolationSpeed\' задано EMassLookAtInterpolationSpeed::Custom
Метод регистрирует возникающие ошибки (например, отсутствие связанной массовой сущности для средства просмотра)

`` /Script/MassAIBehavior.MassLookAtSubsystem:CreateLookAtActorRequest ``

## `` MassLookAtSubsystem:CreateLookAtPositionRequest ``

Создаёт новый запрос LookAt с заданными параметрами для массовой сущности, связанной с \'ViewerActor\', если таковая имеется.
@param ViewerActor Актор, связанный с массовой сущностью, которая должна выполнять LookAt
@param Priority Приоритет, присвоенный запросу, который повлияет на выбранный запрос среди множества других запросов, направленных одной и той же сущности
@param TargetLocation Статическое местоположение, используемое в качестве цели
@param InterpolationSpeed Необязательный параметр для использования заданной скорости интерполяции
@param CustomInterpolationSpeed Необязательный параметр для указания настраиваемой скорости интерполяции, когда для \'InterpolationSpeed\' задано EMassLookAtInterpolationSpeed::Custom
Метод регистрирует возникающие ошибки (например, отсутствие связанной массовой сущности).

`` /Script/MassAIBehavior.MassLookAtSubsystem:CreateLookAtPositionRequest ``

## `` MassLookAtSubsystem:DeleteRequest ``

Удаляет указанный запрос из активных запросов LookAt.
В случае сбоя метод зарегистрирует ошибку (например, при недопустимом дескрипторе запроса).

`` /Script/MassAIBehavior.MassLookAtSubsystem:DeleteRequest ``

