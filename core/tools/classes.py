#!/usr/bin/env python3
"""Writes core/src/classes.txt, what core/src/classes.rs knows about Roblox's classes, from Roblox's
API dump: python3 core/tools/classes.py Mini-API-Dump.json > core/src/classes.txt

Three parts, with an empty line between them:
- the types: a name, and what it extends
- the members, sorted: a name, and the types that add it. A property that could as well be a child's
  name isn't in there, as `character.Head` says nothing about the character
- the events that hand over an object, sorted: event class type type ... (- for anything else)
"""
import json, sys

# the data types, which the dump doesn't have
DATA = """
RBXScriptSignal Connect ConnectParallel Once Wait
RBXScriptConnection Disconnect Connected
UDim2 X Y Width Height Lerp
UDim Scale Offset
Color3 R G B r g b Lerp ToHSV ToHex
CFrame Position Rotation X Y Z p x y z LookVector RightVector UpVector XVector YVector ZVector lookVector rightVector upVector Inverse inverse Lerp lerp Orthonormalize ToWorldSpace ToObjectSpace PointToWorldSpace PointToObjectSpace VectorToWorldSpace VectorToObjectSpace toWorldSpace toObjectSpace pointToWorldSpace pointToObjectSpace vectorToWorldSpace vectorToObjectSpace GetComponents components ToEulerAngles ToEulerAnglesXYZ ToEulerAnglesYXZ ToOrientation ToAxisAngle toEulerAnglesXYZ toAxisAngle FuzzyEq AngleBetween
Vector3 X Y Z x y z Magnitude Unit magnitude unit Abs Ceil Floor Sign Cross Angle Dot FuzzyEq Lerp Max Min
Vector2 X Y x y Magnitude Unit magnitude unit Abs Ceil Floor Sign Cross Angle Dot FuzzyEq Lerp Max Min
Vector3int16 X Y Z
Vector2int16 X Y
Rect Min Max Width Height
Ray Origin Direction Unit ClosestPoint Distance
Region3 CFrame Size ExpandToGrid
Region3int16 Min Max
RaycastResult Distance Instance Material Position Normal
TweenInfo EasingStyle EasingDirection Time DelayTime RepeatCount Reverses
NumberRange Min Max
NumberSequence Keypoints
ColorSequence Keypoints
NumberSequenceKeypoint Time Value Envelope
ColorSequenceKeypoint Time Value
BrickColor Number Name Color r g b
DateTime UnixTimestamp UnixTimestampMillis ToUniversalTime ToLocalTime ToIsoDate FormatUniversalTime FormatLocalTime
Font Family Weight Style Bold
PhysicalProperties Density Friction Elasticity FrictionWeight ElasticityWeight AcousticAbsorption
PathWaypoint Action Position Label
Random NextNumber NextInteger NextUnitVector Shuffle Clone
Axes X Y Z Top Bottom Left Right Back Front
Faces Top Bottom Left Right Back Front
EnumItem Name Value EnumType IsA
Enum GetEnumItems FromName FromValue
OverlapParams FilterDescendantsInstances FilterType MaxParts CollisionGroup RespectCanCollide Tolerance BruteForceAllSlow AddToFilter
RaycastParams FilterDescendantsInstances FilterType IgnoreWater CollisionGroup RespectCanCollide BruteForceAllSlow AddToFilter
FloatCurveKey Interpolation Time Value LeftTangent RightTangent
RotationCurveKey Interpolation Time Value LeftTangent RightTangent
ValueCurveKey Interpolation Time Value LeftTangent RightTangent
Path2DControlPoint Position LeftTangent RightTangent
CatalogSearchParams SearchKeyword MinPrice MaxPrice SortType SortAggregation CategoryFilter SalesTypeFilter BundleTypes AssetTypes IncludeOffSale CreatorName CreatorType CreatorId Limit
DockWidgetPluginGuiInfo InitialEnabled InitialEnabledShouldOverrideRestore FloatingXSize FloatingYSize MinWidth MinHeight
Secret AddPrefix AddSuffix
Content SourceType Uri Object Opaque
SecurityCapabilities Add Remove Contains
"""

classes = json.load(open(sys.argv[1]))["Classes"]
names = {c["Name"] for c in classes}


def word(name):
    return name.isidentifier()


def childlike(c, m):
    # an object, or a body part: `HumanoidDescription.Head` is a number, `character.Head` a part
    return m["MemberType"] == "Property" and (
        m["ValueType"]["Category"] == "Class" or m["Name"] in names or c["Name"] == "HumanoidDescription"
    )


# (a member two types have and one of them only as something childlike is left out of both)
unsure = {m["Name"] for c in classes for m in c["Members"] if childlike(c, m)}
types, members, events = [], {}, []


def add(name, parent, list):
    types.append(f"{name} {parent}".strip())
    for m in list:
        if m not in unsure:
            members.setdefault(m, []).append(name)


for c in classes:
    if word(c["Name"]):
        add(c["Name"], c["Superclass"] if c["Superclass"] in names else "", {m["Name"] for m in c["Members"] if word(m["Name"])})
        for m in c["Members"]:
            if m["MemberType"] == "Event":
                given = [p["Type"]["Name"] if p["Type"]["Category"] == "Class" else "-" for p in m["Parameters"]]
                if any(t != "-" for t in given):
                    events.append(" ".join([m["Name"], c["Name"], *given]))
for line in DATA.strip().splitlines():
    name, *list = line.split()
    add(name, "", list)
# (methods that give an event)
for method in ("GetInstanceAddedSignal", "GetInstanceRemovedSignal"):
    events.append(f"{method} CollectionService Instance")
print("\n".join(types), "\n".join(sorted(" ".join([m, *t]) for m, t in members.items())), "\n".join(sorted(events)), sep="\n\n")
