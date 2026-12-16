"""The Screens check's made-up person for Plenty Find (made-up data only): two made-up places, Home and School, at
made-up spots in a park in Brisbane's centre, with arrive alerts. Printed as the seed that
crates/logic/examples/screens_seed.rs writes the way the app keeps it (tools/screens_seed.sh puts it on the
emulator)."""
import json
def place(n, name, kind, lat, lon, radius, arrives=True):
    alerts = [{"who": "everyone", "on": "arrive"}] if arrives else []
    return {"collection": "find", "id": f"me-seed{n}", "data": dict(
        kind="place", name=name, kind_of=kind, lat=lat, lon=lon, radius_m=radius, owner="household", alerts=alerts)}
records = [
    place(1, "Home", "home", -27.4740, 153.0300, 100),
    place(2, "School", "school", -27.4760, 153.0280, 150, arrives=False),
]
state = {"welcomed": False, "me": "me", "shared": {
    "plenty_theme_mode": 3, "plenty_screenshots_asked": True, "plenty_secure_screen": False}}
print(json.dumps({"files": {"find-app.json": state}, "records": records}))
