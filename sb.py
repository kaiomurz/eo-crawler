import pandas as pd

search_df = pd.read_json("search.json")
print(search_df.head())
print(search_df.shape)
print(search_df.columns)
print(search_df.index)
for track in search_df["tracks"][0]:
    print(track)
    print("\n\n\n")
