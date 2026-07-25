import requests
from concurrent.futures import ThreadPoolExecutor

API_KEY = ""

def taste(username_one: str, username_two: str, limit: int =50):
    if limit >= 200: limit = 200
    session = requests.Session()

    def get_max_pages(username: str):
        url_one = f"https://ws.audioscrobbler.com/2.0/?method=user.gettopartists&user={username}&api_key={API_KEY}&format=json"
        req_one = session.get(url=url_one)

        result_one = req_one.json()

        totalPages = int(result_one["topartists"]["@attr"]["totalPages"])
        return totalPages

    def get_all_pages(username, limit, total_pages):
        with ThreadPoolExecutor(max_workers=10) as executor:
                results = list(executor.map(
                    lambda page: get_page(username, page, limit),
                    range(1, total_pages + 1)
                ))
        return results
    
    def get_page(username: str, page: int, limit: int):
        URL = f"https://ws.audioscrobbler.com/2.0/?method=user.gettopartists&user={username}&api_key={API_KEY}&format=json&limit={limit}&page={page}"
        req = session.get(URL)
        json = req.json()
        result = []
        for artist in json["topartists"]["artist"]:
            result.append(
                dict(url=artist["url"],
                playcount=artist["playcount"],
                name=artist["name"])
            )
        return result

    user_one_results = get_all_pages(
    username_one,
    limit,
    get_max_pages(username_one)
)

    user_two_results = get_all_pages(
        username_two,
        limit,
        get_max_pages(username_two)
    )

    # Flatten the pages
    user_one_results = [
        artist
        for page in user_one_results
        for artist in page
    ]

    user_two_results = [
        artist
        for page in user_two_results
        for artist in page
    ]

    # Create O(1) lookup for user two
    results_two = {
        artist["name"]: artist
        for artist in user_two_results
    }

    end_result = []

    for artist_one in user_one_results:

        artist_two = results_two.get(artist_one["name"])

        if artist_two is None:
            continue

        playcount_one = int(artist_one["playcount"])
        playcount_two = int(artist_two["playcount"])

        if playcount_one > playcount_two:
            winner = username_one
            result = f"{playcount_one} > {playcount_two}"

        elif playcount_one < playcount_two:
            winner = username_two
            result = f"{playcount_one} < {playcount_two}"

        else:
            winner = "Tie"
            result = f"{playcount_one} == {playcount_two}"

        end_result.append({
            "Winner": winner,
            "Name": artist_one["name"],
            "Playcount": max(playcount_one, playcount_two),
            "URL": artist_one["url"],
            "result": result
        })
    print(end_result)

results = taste("dhmu", "dhmu")
