using UnrealBuildTool;
public class AtlasReflection : ModuleRules {
    public AtlasReflection(ReadOnlyTargetRules Target) : base(Target) {
        PrivateDependencyModuleNames.AddRange(new[] { "Core", "CoreUObject", "Engine", "Json", "Kismet", "BlueprintGraph", "UnrealEd" });
    }
}
